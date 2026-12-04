// Filtro dei contenuti espliciti/adulti per l'uso in classe.
// Non è un filtro linguistico generale: interviene solo su termini sessuali,
// anatomici espliciti e materiali per adulti. L'utente può riattivarli dalle
// impostazioni quando il contesto è appropriato.

import onlineTerms from "./explicit-online.json" with { type: "json" };

const EXPLICIT_TERMS = [
  "vagina",
  "vaginale",
  "vulva",
  "clitoride",
  "clitoris",
  "pene",
  "penis",
  "testicolo",
  "testicoli",
  "scroto",
  "sperma",
  "spermatozoi",
  "erezione",
  "orgasmo",
  "sesso",
  "sessuale",
  "sessualità",
  "porno",
  "pornografia",
  "pornografico",
  "masturbazione",
  "masturbarsi",
  "nudo",
  "nuda",
  "nudi",
  "nude",
  "seno",
  "capezzolo",
  "capezzoli",
  "prostata",
  "utero",
  "mestruazioni",
  "mestruale",
  "pap test",
  "preservativo",
  "profilattico",
  "erotico",
  "erotica",
  "spogliarello",
  "prostituta",
  "prostituto",
  "bordello",
  // English labels and meanings from imported/online pictogram catalogs.
  "vaginal",
  "vaginally",
  "vaginas",
  "vulvar",
  "vulval",
  "clitoral",
  "penile",
  "penises",
  "testicle",
  "testicles",
  "scrotal",
  "semen",
  "sperm",
  "spermatozoon",
  "spermatozoa",
  "erect",
  "erectile",
  "erection",
  "erections",
  "orgasm",
  "orgasms",
  "orgasmic",
  "sex",
  "sexual",
  "sexually",
  "sexuality",
  "sexualized",
  "sexualised",
  "sexually explicit",
  "sexual intercourse",
  "oral sex",
  "anal sex",
  "porn",
  "porno",
  "pornography",
  "pornographic",
  "masturbate",
  "masturbates",
  "masturbated",
  "masturbating",
  "masturbation",
  "naked",
  "nudity",
  "nude",
  "nudes",
  "breast",
  "breasts",
  "breasted",
  "nipple",
  "nipples",
  "prostate",
  "prostatic",
  "uterus",
  "uterine",
  "menstruation",
  "menstrual",
  "menstruate",
  "menstruating",
  "condom",
  "condoms",
  "contraceptive",
  "contraception",
  "erotic",
  "erotica",
  "erotically",
  "striptease",
  "stripper",
  "prostitute",
  "prostitutes",
  "prostitution",
  "brothel",
  "brothels",
  "dildo",
  "dildos",
  "vibrator",
  "vibrators",
  "ejaculate",
  "ejaculated",
  "ejaculation",
  "ejaculations",
  "fellatio",
  "cunnilingus",
  "intercourse",
  "genitals",
  "genital",
  "labia",
  "pubic",
  "pubis",
  "fuck",
  "fucked",
  "fucking",
  "fucker",
  ...onlineTerms,
];

function normalize(value: string): string {
  return value
    .toLocaleLowerCase("it")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

const explicitPatterns = [...new Set(EXPLICIT_TERMS.map(normalize))];

export function isExplicitContent(...values: Array<string | null | undefined>): boolean {
  // Le parole composte sono delimitate come le singole parole; non si uniscono
  // frammenti di campi diversi. Le etichette alimentari non descrivono anatomia umana.
  return values.some((value) => {
    if (!value) return false;
    const text = ` ${normalize(value)
      .replace(/\b(chicken|turkey|duck) breasts?\b/g, "$1")
      .replace(/\b(petto|seno) (di )?(pollo|tacchino|anatra)\b/g, "$3")} `;
    return explicitPatterns.some((term) => text.includes(` ${term} `));
  });
}

export function filterExplicit<T>(
  items: T[],
  textOf: (item: T) => Array<string | null | undefined>,
  includeExplicit: boolean,
): T[] {
  if (includeExplicit) return items;
  return items.filter((item) => !isExplicitContent(...textOf(item)));
}
