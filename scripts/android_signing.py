#!/usr/bin/env python3
"""Firma release degli APK Android di CAA Writer.

La cartella `src-tauri/gen/android` è generata da `tauri android init` e non è
versionata: la configurazione di firma viene quindi riapplicata dal comando
`prepare` dopo ogni rigenerazione del progetto.

La chiave privata non entra mai nel repository. In locale vive in
`~/.caa-writer/android/` (o dove indica `CAA_ANDROID_KEYSTORE_PATH`); in CI
arriva dal secret `ANDROID_KEYSTORE_BASE64` e viene decodificata in una
cartella ignorata da Git.

Sottocomandi:
    init            crea la keystore RSA permanente e il file delle credenziali
    export-secret   stampa i valori da copiare nei GitHub Actions Secrets
    prepare         scrive signing.properties e configura Gradle
    check-secrets   controlla che le credenziali di firma siano disponibili
    build           prepare + build APK + verifica + copia in dist-release
    verify          controlla allineamento e schemi di firma di un APK
    sign            allinea e firma un APK già compilato (ripiego)
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import os
import re
import secrets
import shutil
import string
import subprocess
import sys
import zipfile
from pathlib import Path
from typing import Dict, List, Optional

ROOT = Path(__file__).resolve().parent.parent
ANDROID_DIR = ROOT / "src-tauri" / "gen" / "android"
APP_GRADLE = ANDROID_DIR / "app" / "build.gradle.kts"
SIGNING_PROPERTIES = ANDROID_DIR / "signing.properties"
SIGNING_DIR = ANDROID_DIR / ".signing"
DEFAULT_HOME = Path.home() / ".caa-writer" / "android"
DEFAULT_KEYSTORE = DEFAULT_HOME / "caa-writer-release.keystore"
DEFAULT_ENV_FILE = DEFAULT_HOME / "keystore.env"
DEFAULT_ALIAS = "caa-writer"

MARKER_BEGIN = "// BEGIN CAA ANDROID SIGNING"
MARKER_END = "// END CAA ANDROID SIGNING"

# Impronta SHA-256 del certificato pubblico della chiave di release: non è un
# segreto (viaggia dentro ogni APK) e serve a impedire che una chiave diversa
# firmi una versione destinata alla distribuzione. Se la chiave viene
# deliberatamente sostituita, aggiorna questa costante e la documentazione.
EXPECTED_CERT_SHA256 = (
    "14:D5:7C:11:E0:81:48:A6:69:B3:C9:B8:60:79:12:01:EF:E3:4D:0E:77:"
    "CE:12:1F:A2:FE:40:11:3E:24:6F:FF"
)

ENV_KEYSTORE_PATH = "CAA_ANDROID_KEYSTORE_PATH"
ENV_KEYSTORE_PASSWORD = "CAA_ANDROID_KEYSTORE_PASSWORD"
ENV_KEY_ALIAS = "CAA_ANDROID_KEY_ALIAS"
ENV_KEY_PASSWORD = "CAA_ANDROID_KEY_PASSWORD"
ENV_KEYSTORE_BASE64 = "CAA_ANDROID_KEYSTORE_BASE64"

GRADLE_BLOCK = f"""{MARKER_BEGIN} — generato da scripts/android_signing.py.
// Non modificare a mano: `prepare` riscrive questo blocco dopo ogni
// `tauri android init`. Le credenziali arrivano da variabili d'ambiente
// oppure da `signing.properties` nella radice del progetto Android; entrambi
// restano fuori dal repository.
dependencies {{
    implementation("com.microsoft.onnxruntime:onnxruntime-android:1.23.2")
}}

val caaSigningProperties = Properties()
val caaSigningFile = rootProject.file("signing.properties")
if (caaSigningFile.isFile) {{
    caaSigningFile.inputStream().use {{ caaSigningProperties.load(it) }}
}}

fun caaSigningValue(envName: String, key: String): String? {{
    val fromEnv = System.getenv(envName)
    if (fromEnv != null && fromEnv.isNotBlank()) {{
        return fromEnv
    }}
    return caaSigningProperties.getProperty(key)?.takeIf {{ it.isNotBlank() }}
}}

val caaStorePath = caaSigningValue("{ENV_KEYSTORE_PATH}", "storeFile")
val caaStoreFile = caaStorePath?.let {{ file(it) }}

if (caaStoreFile != null && caaStoreFile.isFile) {{
    android {{
        val caaConfig = signingConfigs.findByName("release")
            ?: signingConfigs.create("release")
        caaConfig.storeFile = caaStoreFile
        caaConfig.storePassword =
            caaSigningValue("{ENV_KEYSTORE_PASSWORD}", "storePassword")
        caaConfig.keyAlias = caaSigningValue("{ENV_KEY_ALIAS}", "keyAlias")
        caaConfig.keyPassword =
            caaSigningValue("{ENV_KEY_PASSWORD}", "keyPassword")
        // v2/v3 richiesti da Android 7+; v1 resta richiesto qui e viene
        // applicato solo se la minima versione lo rende necessario (< 24).
        caaConfig.enableV1Signing = true
        caaConfig.enableV2Signing = true
        caaConfig.enableV3Signing = true
        caaConfig.enableV4Signing = false
        buildTypes.getByName("release").signingConfig = caaConfig
        logger.lifecycle(
            "CAA Writer: APK release firmato con l'alias '${{caaConfig.keyAlias}}'."
        )
    }}
}} else {{
    logger.lifecycle(
        "CAA Writer: keystore Android assente; l'APK release resterà non firmato. " +
            "Esegui `python3 scripts/android_signing.py prepare`."
    )
}}
// Sui dischi exFAT e sulle cartelle condivise macOS crea file AppleDouble
// `._*` accanto a quelli generati. R8 li tratta come classi e la build
// fallisce, quindi si eliminano prima di compilare e impacchettare.
//
// La cache di configurazione di Gradle non permette di leggere `project`
// durante l'esecuzione: i percorsi si catturano qui, alla configurazione, e
// l'azione di pulizia lavora solo su stringhe.
val caaBuildDirPath = layout.buildDirectory.get().asFile.absolutePath
val caaJniLibsPath = file("src/main/jniLibs").absolutePath
val caaAppledoubleRoots = listOf(caaBuildDirPath, caaJniLibsPath)
tasks.configureEach {{
    if (name.startsWith("minify") || name.startsWith("package") ||
        name.startsWith("assemble") || name.startsWith("merge")
    ) {{
        val roots = caaAppledoubleRoots
        doFirst {{
            roots.forEach {{ rootPath ->
                val root = File(rootPath)
                if (root.isDirectory) {{
                    root.walkTopDown().forEach {{ entry ->
                        if (entry.isFile && entry.name.startsWith("._")) {{
                            entry.delete()
                        }}
                    }}
                }}
            }}
        }}
    }}
}}
// Le risorse del motore (dizionari, pittogrammi core, modelli, schede e
// libreria) entrano nell'APK una sola volta, come asset: il motore Rust le
// estrae al primo avvio. Prima erano incorporate con `include_bytes!` in ogni
// libreria nativa, una per ABI, e l'APK universale arrivava a 675 MB.
//
// La cartella è "generata" e dichiarata con la Variant API: AGP non accetta
// provider nel SourceSet e i task che leggono gli asset senza dipendenza
// dichiarata (per esempio i report di lint) farebbero fallire la build.
abstract class CaaCopyEngineResources : org.gradle.api.DefaultTask() {{
    @get:org.gradle.api.tasks.InputDirectory
    abstract val resourceRoot: org.gradle.api.file.DirectoryProperty

    @get:org.gradle.api.tasks.OutputDirectory
    abstract val outputDir: org.gradle.api.file.DirectoryProperty

    @get:javax.inject.Inject
    abstract val fileSystem: org.gradle.api.file.FileSystemOperations

    @org.gradle.api.tasks.TaskAction
    fun copyResources() {{
        fileSystem.sync {{
            from(resourceRoot)
            into(outputDir.get().asFile)
            include(
                "dictionaries/**",
                "symbol-packs/core/**",
                "templates/**",
                "boards/**",
                "library/templates/**",
                "library/boards/**",
                "library/manifest.json"
            )
            // macOS ricrea `._*` di continuo su questo disco exFAT: senza
            // esclusione finirebbero dentro l'APK.
            exclude("**/._*", "**/.DS_Store")
        }}
    }}
}}

val caaEngineResources =
    tasks.register<CaaCopyEngineResources>("caaCopyEngineResources") {{
        resourceRoot.set(rootProject.layout.projectDirectory.dir("../../../resources"))
        outputDir.set(layout.buildDirectory.dir("generated/caaAssets"))
        description = "Copia le risorse del motore negli asset dell'APK."
    }}

androidComponents {{
    onVariants {{ variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(
            caaEngineResources,
            CaaCopyEngineResources::outputDir
        )
    }}
}}
{MARKER_END}
"""


class SigningError(RuntimeError):
    """Errore esplicito, mostrato senza stack trace."""


SECRET_FLAGS = {"-storepass", "-keypass", "--ks-pass", "--key-pass"}


def masked(command: List[str]) -> str:
    """Nasconde le password prima di stampare un comando nei log."""
    result: List[str] = []
    hide_next = False
    for token in command:
        if hide_next:
            result.append("********")
            hide_next = False
        elif token in SECRET_FLAGS:
            result.append(token)
            hide_next = True
        elif token.startswith("pass:"):
            result.append("pass:********")
        else:
            result.append(token)
    return " ".join(result)


def run(
    command: List[str],
    cwd: Optional[Path] = None,
    capture: bool = False,
    echo: bool = True,
) -> str:
    if echo:
        print(f"$ {masked(command)}")
    result = subprocess.run(
        command,
        cwd=str(cwd or ROOT),
        text=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.STDOUT if capture else None,
    )
    if capture and result.stdout and echo:
        print(result.stdout.rstrip())
    if result.returncode != 0:
        detail = ""
        if capture and result.stdout:
            detail = "\n" + "\n".join(result.stdout.rstrip().splitlines()[-15:])
        raise SigningError(
            f"comando fallito ({result.returncode}): {masked(command)}{detail}"
        )
    return result.stdout or ""


def sdk_root(explicit: Optional[str] = None) -> Path:
    candidates = [
        explicit,
        os.environ.get("ANDROID_HOME"),
        os.environ.get("ANDROID_SDK_ROOT"),
        str(Path.home() / "Library" / "Android" / "sdk"),
        str(Path.home() / "Android" / "Sdk"),
        "/opt/homebrew/share/android-commandlinetools",
    ]
    for candidate in candidates:
        if candidate and (Path(candidate) / "build-tools").is_dir():
            return Path(candidate)
    raise SigningError(
        "Android SDK non trovato: imposta ANDROID_HOME o passa --sdk."
    )


def build_tool(name: str, explicit: Optional[str] = None) -> Path:
    root = sdk_root(explicit) / "build-tools"
    versions = sorted(
        (entry for entry in root.iterdir() if entry.is_dir()),
        key=lambda entry: [int(part) if part.isdigit() else 0 for part in re.split(r"[.-]", entry.name)],
        reverse=True,
    )
    for version in versions:
        tool = version / name
        if tool.is_file() and os.access(tool, os.X_OK):
            return tool
    raise SigningError(f"{name} non trovato in {root}.")


def random_password(length: int = 40) -> str:
    alphabet = string.ascii_letters + string.digits
    return "".join(secrets.choice(alphabet) for _ in range(length))


def read_env_file(path: Path) -> Dict[str, str]:
    values: Dict[str, str] = {}
    if not path.is_file():
        return values
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        values[key.strip()] = value.strip().strip("'\"")
    return values


def write_private(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    os.chmod(path.parent, 0o700)
    path.write_text(text, encoding="utf-8")
    os.chmod(path, 0o600)


def remove_appledouble(root: Path) -> int:
    """Rimuove i sidecar `._*` che Gradle interpreta come classi o risorse."""
    removed = 0
    if not root.is_dir():
        return 0
    for path in root.rglob("._*"):
        if path.is_file():
            path.unlink()
            removed += 1
    return removed


def resolve_credentials(args: argparse.Namespace) -> Dict[str, str]:
    env_file = Path(getattr(args, "env_file", None) or DEFAULT_ENV_FILE)
    file_values = read_env_file(env_file)

    def pick(cli_value: Optional[str], env_name: str, file_key: str) -> Optional[str]:
        if cli_value:
            return cli_value
        from_env = os.environ.get(env_name)
        if from_env:
            return from_env
        return file_values.get(file_key)

    # Il file locale usa gli stessi nomi delle variabili d'ambiente, così una
    # sola definizione vale per terminale, IDE e CI.
    store = pick(getattr(args, "keystore", None), ENV_KEYSTORE_PATH, ENV_KEYSTORE_PATH)
    alias = pick(getattr(args, "alias", None), ENV_KEY_ALIAS, ENV_KEY_ALIAS)
    store_password = pick(
        getattr(args, "store_password", None),
        ENV_KEYSTORE_PASSWORD,
        ENV_KEYSTORE_PASSWORD,
    )
    key_password = pick(
        getattr(args, "key_password", None), ENV_KEY_PASSWORD, ENV_KEY_PASSWORD
    ) or store_password

    if not store:
        raise SigningError(
            "keystore non indicata: esegui `python3 scripts/android_signing.py init` "
            f"oppure imposta {ENV_KEYSTORE_PATH}."
        )
    if not store_password:
        raise SigningError(
            f"password della keystore assente: imposta {ENV_KEYSTORE_PASSWORD} "
            f"o crea {env_file} con `init`."
        )
    if not alias:
        raise SigningError(
            f"alias della chiave assente: imposta {ENV_KEY_ALIAS} o usa `init`."
        )

    return {
        "storeFile": str(Path(store).expanduser().resolve()),
        "storePassword": store_password,
        "keyAlias": alias,
        "keyPassword": key_password or "",
        "envFile": str(env_file),
    }


def keytool() -> str:
    found = shutil.which("keytool")
    if found:
        return found
    java_home = os.environ.get("JAVA_HOME")
    if java_home:
        candidate = Path(java_home) / "bin" / "keytool"
        if candidate.is_file():
            return str(candidate)
    raise SigningError("keytool non trovato: installa un JDK 17 e imposta JAVA_HOME.")


def command_init(args: argparse.Namespace) -> int:
    keystore = Path(args.keystore or DEFAULT_KEYSTORE).expanduser()
    env_file = Path(args.env_file or DEFAULT_ENV_FILE).expanduser()
    alias = args.alias or DEFAULT_ALIAS

    if keystore.exists():
        raise SigningError(
            f"la keystore {keystore} esiste già: non viene mai sovrascritta. "
            "Una chiave persa o sostituita impedisce gli aggiornamenti dell'app."
        )
    if env_file.exists() and not args.force_env:
        raise SigningError(
            f"{env_file} esiste già: usa --force-env solo se le credenziali "
            "corrispondono davvero alla keystore."
        )
    if args.keysize < 2048:
        raise SigningError("la chiave deve essere RSA da almeno 2048 bit.")

    password = args.store_password or random_password()
    keystore.parent.mkdir(parents=True, exist_ok=True)
    os.chmod(keystore.parent, 0o700)

    run(
        [
            keytool(),
            "-genkeypair",
            "-keystore",
            str(keystore),
            "-storetype",
            "PKCS12",
            "-alias",
            alias,
            "-keyalg",
            "RSA",
            "-keysize",
            str(args.keysize),
            "-validity",
            str(args.validity_days),
            "-storepass",
            password,
            "-keypass",
            password,
            "-dname",
            args.dname,
        ]
    )
    os.chmod(keystore, 0o600)

    details = run(
        [
            keytool(),
            "-list",
            "-v",
            "-keystore",
            str(keystore),
            "-storepass",
            password,
            "-alias",
            alias,
        ],
        capture=True,
        echo=False,
    )
    match = re.search(r"SHA256:\s*([0-9A-Fa-f:]+)", details)
    sha256 = match.group(1).strip() if match else "(non leggibile)"

    write_private(
        env_file,
        "\n".join(
            [
                "# Credenziali della keystore Android di CAA Writer.",
                "# File privato: non versionare, non condividere, conserva un backup.",
                f"# Certificato SHA-256: {sha256}",
                f"{ENV_KEYSTORE_PATH}={keystore}",
                f"{ENV_KEYSTORE_PASSWORD}={password}",
                f"{ENV_KEY_ALIAS}={alias}",
                f"{ENV_KEY_PASSWORD}={password}",
                "",
            ]
        ),
    )

    print()
    print(f"Keystore:   {keystore}")
    print(f"Credenziali:{env_file}")
    print(f"Alias:      {alias}")
    print(f"RSA:        {args.keysize} bit, validità {args.validity_days} giorni")
    print(f"SHA-256:    {sha256}")
    print()
    print("Conserva una copia di sicurezza di entrambi i file: senza la chiave")
    print("non è possibile firmare aggiornamenti installabili sopra l'app esistente.")
    return 0


def command_export_secret(args: argparse.Namespace) -> int:
    credentials = resolve_credentials(args)
    store = Path(credentials["storeFile"])
    if not store.is_file():
        raise SigningError(f"keystore non trovata: {store}")
    encoded = base64.b64encode(store.read_bytes()).decode("ascii")
    print("# Valori da copiare nei GitHub Actions Secrets del repository.")
    print("# Non incollarli in issue, commit, log o chat pubbliche.")
    print(f"ANDROID_KEYSTORE_BASE64={encoded}")
    print(f"ANDROID_KEYSTORE_PASSWORD={credentials['storePassword']}")
    print(f"ANDROID_KEY_ALIAS={credentials['keyAlias']}")
    print(f"ANDROID_KEY_PASSWORD={credentials['keyPassword']}")
    return 0


def patch_gradle() -> None:
    if not APP_GRADLE.is_file():
        raise SigningError(
            f"{APP_GRADLE} non esiste: esegui prima `npm run tauri android init`."
        )
    text = APP_GRADLE.read_text(encoding="utf-8")
    if MARKER_BEGIN in text and MARKER_END in text:
        start = text.index(MARKER_BEGIN)
        end = text.index(MARKER_END) + len(MARKER_END)
        text = text[:start].rstrip() + "\n\n" + text[end:].lstrip("\n")
    text = text.rstrip() + "\n\n" + GRADLE_BLOCK
    APP_GRADLE.write_text(text, encoding="utf-8")
    print(f"configurazione Gradle aggiornata: {APP_GRADLE}")


def write_signing_properties(credentials: Dict[str, str]) -> None:
    write_private(
        SIGNING_PROPERTIES,
        "\n".join(
            [
                "# Generato da scripts/android_signing.py — non versionare.",
                f"storeFile={credentials['storeFile']}",
                f"storePassword={credentials['storePassword']}",
                f"keyAlias={credentials['keyAlias']}",
                f"keyPassword={credentials['keyPassword']}",
                f"certSha256={credentials.get('certSha256', '')}",
                "",
            ]
        ),
    )
    print(f"credenziali scritte in {SIGNING_PROPERTIES} (permessi 600)")


def prepare_from_base64() -> Dict[str, str]:
    encoded = os.environ.get(ENV_KEYSTORE_BASE64)
    if not encoded:
        raise SigningError(
            f"{ENV_KEYSTORE_BASE64} non impostata: in CI la keystore deve arrivare "
            "dal secret ANDROID_KEYSTORE_BASE64."
        )
    try:
        raw = base64.b64decode(encoded, validate=True)
    except ValueError as error:
        raise SigningError(f"{ENV_KEYSTORE_BASE64} non è base64 valido: {error}")
    if len(raw) < 1024:
        raise SigningError("il contenuto decodificato non sembra una keystore PKCS12.")

    target = SIGNING_DIR / "release.keystore"
    target.parent.mkdir(parents=True, exist_ok=True)
    os.chmod(target.parent, 0o700)
    target.write_bytes(raw)
    os.chmod(target, 0o600)
    print(f"keystore decodificata in {target} (permessi 600)")

    alias = os.environ.get(ENV_KEY_ALIAS)
    password = os.environ.get(ENV_KEYSTORE_PASSWORD)
    key_password = os.environ.get(ENV_KEY_PASSWORD) or password
    if not alias or not password:
        raise SigningError(
            f"servono {ENV_KEY_ALIAS} e {ENV_KEYSTORE_PASSWORD} insieme alla keystore."
        )
    return {
        "storeFile": str(target),
        "storePassword": password,
        "keyAlias": alias,
        "keyPassword": key_password,
        "envFile": "(variabili d'ambiente)",
    }


def normalize_fingerprint(value: str) -> str:
    return re.sub(r"[^0-9A-Fa-f]", "", value).upper()


def check_keystore(credentials: Dict[str, str]) -> str:
    """Legge la keystore e restituisce l'impronta SHA-256 del certificato."""
    store = Path(credentials["storeFile"])
    if not store.is_file() or store.stat().st_size == 0:
        raise SigningError(f"keystore assente o vuota: {store}")
    output = run(
        [
            keytool(),
            "-list",
            "-v",
            "-keystore",
            str(store),
            "-storepass",
            credentials["storePassword"],
            "-alias",
            credentials["keyAlias"],
        ],
        capture=True,
        echo=False,
    )
    if credentials["keyAlias"] not in output:
        raise SigningError(f"alias {credentials['keyAlias']} non presente nella keystore.")
    match = re.search(r"SHA256:\s*([0-9A-Fa-f:]+)", output)
    if not match:
        raise SigningError("impronta SHA-256 del certificato non leggibile.")
    return match.group(1).strip()


def command_prepare(args: argparse.Namespace) -> int:
    removed = remove_appledouble(ANDROID_DIR)
    if removed:
        print(f"rimossi {removed} file AppleDouble dal progetto Android generato")
    credentials = prepare_from_base64() if args.from_env else resolve_credentials(args)
    fingerprint = check_keystore(credentials)
    credentials["certSha256"] = fingerprint
    if (
        normalize_fingerprint(fingerprint) != normalize_fingerprint(EXPECTED_CERT_SHA256)
        and not getattr(args, "allow_key_rotation", False)
    ):
        raise SigningError(
            "la keystore non è la chiave di release attesa.\n"
            f"  attesa:  {EXPECTED_CERT_SHA256}\n"
            f"  trovata: {fingerprint}\n"
            "Se la sostituzione è voluta, passa --allow-key-rotation e aggiorna "
            "EXPECTED_CERT_SHA256 in scripts/android_signing.py."
        )
    write_signing_properties(credentials)
    patch_gradle()
    print(
        "firma pronta: alias "
        f"{credentials['keyAlias']}, keystore {credentials['storeFile']}"
    )
    print(f"certificato SHA-256: {fingerprint}")
    return 0


def command_check_secrets(_: argparse.Namespace) -> int:
    missing = [
        name
        for name in (
            ENV_KEYSTORE_BASE64,
            ENV_KEYSTORE_PASSWORD,
            ENV_KEY_ALIAS,
            ENV_KEY_PASSWORD,
        )
        if not os.environ.get(name)
    ]
    if missing:
        raise SigningError(
            "secret di firma mancanti: "
            + ", ".join(missing)
            + ". Configurali con `python3 scripts/android_signing.py export-secret` "
            "e la documentazione in docs/ANDROID_SIGNING.md."
        )
    print("secret di firma presenti")
    return 0


def apk_metadata(apk: Path, sdk: Optional[str]) -> Dict[str, str]:
    try:
        aapt2 = build_tool("aapt2", sdk)
    except SigningError:
        return {}
    output = run(
        [str(aapt2), "dump", "badging", str(apk)], capture=True, echo=False
    )
    metadata: Dict[str, str] = {}
    for line in output.splitlines():
        if line.startswith("package:"):
            for key in ("name", "versionCode", "versionName"):
                match = re.search(rf"{key}='([^']*)'", line)
                if match:
                    metadata[key] = match.group(1)
    return metadata


# Le risorse del motore viaggiano come asset dell'APK (una sola copia per
# tutte le ABI). Se mancano l'app si installa ma non trova dizionari,
# pittogrammi core e libreria: la verifica lo deve impedire prima del rilascio.
# AGP riceve la cartella generata come sorgente degli asset: il contenuto di
# `resources/` finisce direttamente sotto `assets/` (niente prefisso
# aggiuntivo), come legge `src-tauri/src/android_resources.rs`.
ENGINE_ASSET_ROOTS = (
    "assets/dictionaries/",
    "assets/symbol-packs/",
    "assets/templates/",
    "assets/boards/",
    "assets/library/",
)
ENGINE_ASSETS = (
    "assets/dictionaries/it-core.json",
    "assets/symbol-packs/core/manifest.json",
    "assets/library/manifest.json",
)


def check_engine_assets(apk: Path) -> None:
    with zipfile.ZipFile(apk) as archive:
        names = set(archive.namelist())
        missing = [name for name in ENGINE_ASSETS if name not in names]
        if missing:
            raise SigningError(
                "risorse del motore assenti dall'APK: " + ", ".join(missing)
            )
        resources = [
            info
            for info in archive.infolist()
            if info.filename.startswith(ENGINE_ASSET_ROOTS)
        ]
        native = [
            info for info in archive.infolist() if info.filename.startswith("lib/")
        ]
    abis = sorted({info.filename.split("/")[1] for info in native})
    size = sum(info.file_size for info in resources) / 1048576
    compressed = sum(info.compress_size for info in resources) / 1048576
    print(
        f"risorse del motore: {len(resources)} file, "
        f"{size:.1f} MB ({compressed:.1f} MB compressi)"
    )
    print(f"librerie native: {', '.join(abis)}")


def command_verify(args: argparse.Namespace) -> int:
    apk = Path(args.apk).expanduser().resolve()
    if not apk.is_file():
        raise SigningError(f"APK non trovato: {apk}")

    apksigner = build_tool("apksigner", args.sdk)
    zipalign = build_tool("zipalign", args.sdk)

    print(f"APK: {apk}")
    print(f"dimensione: {apk.stat().st_size} byte")
    print(f"SHA-256: {hashlib.sha256(apk.read_bytes()).hexdigest()}")

    output = run(
        [str(apksigner), "verify", "--verbose", "--print-certs", str(apk)],
        capture=True,
        echo=False,
    )
    if "Verifies" not in output:
        raise SigningError("firma non valida: apksigner non conferma l'APK.")
    schemes = {
        "v1": re.search(r"v1 scheme \(JAR signing\): (true|false)", output),
        "v2": re.search(r"v2 scheme \(APK Signature Scheme v2\): (true|false)", output),
        "v3": re.search(r"v3 scheme \(APK Signature Scheme v3\): (true|false)", output),
    }
    enabled = {name: bool(match and match.group(1) == "true") for name, match in schemes.items()}
    if not enabled["v2"] or not enabled["v3"]:
        raise SigningError(
            "l'APK non usa gli schemi v2 e v3 richiesti: " + repr(enabled)
        )
    print(f"firma: Verifies")
    print(f"schemi di firma: v1={enabled['v1']} v2={enabled['v2']} v3={enabled['v3']}")

    digest = re.search(r"certificate SHA-256 digest:\s*([0-9A-Fa-f]+)", output)
    if not digest:
        raise SigningError("impronta del certificato non leggibile da apksigner.")
    expected = args.expected_cert or EXPECTED_CERT_SHA256
    if normalize_fingerprint(digest.group(1)) != normalize_fingerprint(expected):
        raise SigningError(
            "l'APK è firmato con una chiave diversa da quella di release:\n"
            f"  attesa:  {expected}\n"
            f"  trovata: {digest.group(1)}"
        )
    print(f"certificato SHA-256: {expected}")

    run(
        [str(zipalign), "-c", "-P", "16", "-v", "4", str(apk)],
        capture=True,
        echo=False,
    )
    print("allineamento: verificato (4 byte e pagine da 16 KiB)")
    check_engine_assets(apk)

    metadata = apk_metadata(apk, args.sdk)
    if metadata:
        print(
            "package: {name} versione {versionName} (code {versionCode})".format(
                name=metadata.get("name", "?"),
                versionName=metadata.get("versionName", "?"),
                versionCode=metadata.get("versionCode", "?"),
            )
        )
    return 0


def command_sign(args: argparse.Namespace) -> int:
    source = Path(args.apk).expanduser().resolve()
    if not source.is_file():
        raise SigningError(f"APK non trovato: {source}")
    credentials = resolve_credentials(args)
    check_keystore(credentials)

    apksigner = build_tool("apksigner", args.sdk)
    zipalign = build_tool("zipalign", args.sdk)
    target = Path(args.output).expanduser().resolve() if args.output else source.with_name(
        source.stem.replace("-unsigned", "") + "-signed.apk"
    )
    aligned = target.with_name(target.name + ".aligned")

    run([str(zipalign), "-P", "16", "-f", "-p", "4", str(source), str(aligned)])
    run(
        [
            str(apksigner),
            "sign",
            "--ks",
            credentials["storeFile"],
            "--ks-key-alias",
            credentials["keyAlias"],
            "--ks-pass",
            f"pass:{credentials['storePassword']}",
            "--key-pass",
            f"pass:{credentials['keyPassword']}",
            "--v1-signing-enabled",
            "true",
            "--v2-signing-enabled",
            "true",
            "--v3-signing-enabled",
            "true",
            "--v4-signing-enabled",
            "false",
            "--out",
            str(target),
            str(aligned),
        ]
    )
    aligned.unlink(missing_ok=True)
    verify_args = argparse.Namespace(
        apk=str(target), sdk=args.sdk, expected_cert=getattr(args, "expected_cert", None)
    )
    command_verify(verify_args)
    return 0


def app_version() -> str:
    import json

    config = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))
    return str(config["version"])


def newest_apk() -> Path:
    roots = [ANDROID_DIR / "app" / "build" / "outputs" / "apk"]
    candidates = [
        path
        for root in roots
        if root.is_dir()
        for path in root.rglob("*.apk")
        if path.is_file()
    ]
    if not candidates:
        raise SigningError(
            "nessun APK prodotto: controlla l'output di `tauri android build`."
        )
    signed = [path for path in candidates if "unsigned" not in path.name]
    pool = signed or candidates
    return max(pool, key=lambda path: path.stat().st_mtime)


def check_onnx(apk: Path) -> None:
    """Verifica il runtime per ogni ABI dell'app, prima di distribuire l'APK."""
    with zipfile.ZipFile(apk) as archive:
        names = set(archive.namelist())
        abis = {name.split("/")[1] for name in names
                if name.startswith("lib/") and name.endswith("/libcaa_writer_lib.so")}
        if not abis:
            raise SigningError("Libreria nativa CAA Writer assente dall'APK.")
        for abi in sorted(abis):
            runtime = f"lib/{abi}/libonnxruntime.so"
            if runtime not in names or b"OrtGetApiBase" not in archive.read(runtime):
                raise SigningError(f"ONNX Runtime assente o non valido per {abi}.")
            print(f"ONNX Runtime: {abi} verificato")


def command_build(args: argparse.Namespace) -> int:
    command_prepare(args)

    command = ["npm", "run", "tauri", "android", "build", "--", "--apk", "--features", "onnx"]
    if args.target:
        command += ["--target", args.target]
    run(command)

    apk = newest_apk()
    if "unsigned" in apk.name:
        raise SigningError(
            f"Gradle ha prodotto {apk.name}: la firma non è stata applicata. "
            "Verifica signing.properties e la configurazione Gradle."
        )

    verify_args = argparse.Namespace(
        apk=str(apk), sdk=args.sdk, expected_cert=getattr(args, "expected_cert", None)
    )
    command_verify(verify_args)
    check_onnx(apk)

    version = app_version()
    destination = Path(args.output_dir or (ROOT / "dist-release" / version)).expanduser()
    destination.mkdir(parents=True, exist_ok=True)
    final = destination / f"CAA-Writer_{version}_android-universal.apk"
    shutil.copy2(apk, final)
    digest = hashlib.sha256(final.read_bytes()).hexdigest()
    (destination / "SHA256SUMS-android.txt").write_text(
        f"{digest}  {final.name}\n", encoding="utf-8"
    )
    print()
    print(f"APK firmato e verificato: {final}")
    print(f"SHA-256: {digest}")
    return 0


def add_credential_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--keystore", help="percorso della keystore PKCS12")
    parser.add_argument("--store-password", help="password della keystore")
    parser.add_argument("--alias", help="alias della chiave")
    parser.add_argument("--key-password", help="password della chiave")
    parser.add_argument(
        "--env-file",
        help=f"file delle credenziali locale (predefinito: {DEFAULT_ENV_FILE})",
    )


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(
        description="Firma e verifica gli APK Android di CAA Writer."
    )
    subparsers = parser.add_subparsers(dest="command", required=True)

    init = subparsers.add_parser("init", help="crea la keystore permanente")
    init.add_argument("--keystore", default=str(DEFAULT_KEYSTORE))
    init.add_argument("--env-file", default=str(DEFAULT_ENV_FILE))
    init.add_argument("--alias", default=DEFAULT_ALIAS)
    init.add_argument("--keysize", type=int, default=4096)
    init.add_argument("--validity-days", type=int, default=10000)
    init.add_argument(
        "--dname",
        default="CN=CAA Writer, OU=Android, O=MaestroLivio, C=IT",
        help="distinguished name del certificato",
    )
    init.add_argument(
        "--store-password",
        help="password esplicita (sconsigliata: senza, ne viene generata una casuale)",
    )
    init.add_argument(
        "--force-env",
        action="store_true",
        help="riscrive il file delle credenziali se esiste già",
    )
    init.set_defaults(handler=command_init)

    export = subparsers.add_parser(
        "export-secret", help="stampa i valori per i GitHub Actions Secrets"
    )
    add_credential_arguments(export)
    export.set_defaults(handler=command_export_secret)

    prepare = subparsers.add_parser(
        "prepare", help="scrive signing.properties e configura Gradle"
    )
    add_credential_arguments(prepare)
    prepare.add_argument(
        "--from-env",
        action="store_true",
        help=f"decodifica la keystore da {ENV_KEYSTORE_BASE64} (CI)",
    )
    prepare.add_argument(
        "--allow-key-rotation",
        action="store_true",
        help="accetta una chiave diversa da quella attesa (sostituzione voluta)",
    )
    prepare.set_defaults(handler=command_prepare)

    secrets_parser = subparsers.add_parser(
        "check-secrets", help="controlla le variabili d'ambiente di firma"
    )
    secrets_parser.set_defaults(handler=command_check_secrets)

    verify = subparsers.add_parser("verify", help="verifica firma e allineamento")
    verify.add_argument("--apk", required=True)
    verify.add_argument("--sdk", help="percorso dell'Android SDK")
    verify.add_argument(
        "--expected-cert",
        help="impronta SHA-256 attesa del certificato (predefinita: chiave di release)",
    )
    verify.set_defaults(handler=command_verify)

    sign = subparsers.add_parser("sign", help="allinea e firma un APK esistente")
    sign.add_argument("--apk", required=True)
    sign.add_argument("--output", help="percorso dell'APK firmato")
    sign.add_argument("--sdk", help="percorso dell'Android SDK")
    add_credential_arguments(sign)
    sign.set_defaults(handler=command_sign)

    build = subparsers.add_parser(
        "build", help="build APK firmato, verifica e copia in dist-release"
    )
    add_credential_arguments(build)
    build.add_argument(
        "--from-env",
        action="store_true",
        help=f"decodifica la keystore da {ENV_KEYSTORE_BASE64} (CI)",
    )
    build.add_argument("--target", help="target Rust/ABI, per esempio aarch64")
    build.add_argument(
        "--allow-key-rotation",
        action="store_true",
        help="accetta una chiave diversa da quella attesa (sostituzione voluta)",
    )
    build.add_argument("--sdk", help="percorso dell'Android SDK")
    build.add_argument("--output-dir", help="cartella di destinazione dell'APK")
    build.set_defaults(handler=command_build)

    args = parser.parse_args(argv)
    try:
        return args.handler(args)
    except SigningError as error:
        print(f"errore: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
