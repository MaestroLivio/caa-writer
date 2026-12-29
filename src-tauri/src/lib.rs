//! CAA Writer — libreria applicativa Tauri.
//!
//! Ordine di inizializzazione:
//! 1. percorsi (dati utente separati dalle risorse in sola lettura);
//! 2. database SQLite + migrazioni;
//! 3. importazione del pacchetto simboli `core` se il database è vuoto;
//! 4. registrazione dei comandi.

pub mod ai_engine;
#[cfg(any(target_os = "android", test))]
mod android_resources;
pub mod asset_manager;
pub mod automation;
pub mod commands;
pub mod database;
pub mod decision;
pub mod downloads;
pub mod diagnostics;
mod dev_design;
pub mod dev_library;
pub mod document_edit;
pub mod engine;
pub mod export;
pub mod layout;
pub mod layout_edit;
pub mod library_packages;
pub mod library_quality;
pub mod linguistics;
pub mod model;
pub mod paths;
pub mod packages;
pub mod profiles;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod drive_auth;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod drive_sync;
pub mod pictogram_import;
pub mod online_search;
pub mod process;
pub mod speech;
pub mod story;
pub mod studio;
pub mod template_catalog;
pub mod text_io;
pub mod tts_normalize;
pub mod trace;
pub mod universal;
pub mod universal_build;
pub mod voice;
pub mod symbol_search;
pub mod util;

use tauri::Manager;
#[cfg(target_os = "macos")]
use tauri::Emitter;

#[derive(Default)]
pub struct PendingOpen(pub std::sync::Mutex<Option<String>>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Su Windows le finestre di errore di sistema (DLL mancante in un processo
    // figlio) vanno spente subito: l'app deve degradare alla voce di sistema,
    // non chiedere all'utente di chiudere un dialogo.
    #[cfg(windows)]
    crate::process::suppress_system_error_dialogs();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dev_library = std::env::var("CAA_WRITER_DEV_LIBRARY")
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
                || std::env::args().any(|argument| argument == "--dev-library");
            if dev_library {
                if cfg!(debug_assertions) {
                    dev_library::set_enabled(true);
                    eprintln!("[caa-writer] modalità sviluppatore della libreria attiva");
                } else {
                    eprintln!("[caa-writer] modalità sviluppatore ignorata: build di release");
                }
            }
            let pending = PendingOpen::default();
            if let Ok(mut slot) = pending.0.lock() {
                for argument in std::env::args().skip(1) {
                    let lower = argument.to_lowercase();
                    if lower.ends_with(".caadoc") || lower.ends_with(".caaplay") {
                        *slot = Some(argument);
                        break;
                    }
                }
            }
            app.manage(pending);
            let data_dir = app.path().app_data_dir().unwrap_or_else(|_| {
                std::env::temp_dir().join("caa-writer")
            });
            let resources = {
                #[cfg(target_os = "android")]
                {
                    android_resources::install(&data_dir)?
                }
                #[cfg(not(target_os = "android"))]
                {
                    let resource_dir = app.path().resource_dir().ok();
                    let exe_dir = std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|p| p.to_path_buf()));
                    // In redazione si può usare una copia esterna al bundle firmato.
                    // Con un percorso esplicito errato evitare il ripiego sugli originali.
                    let external = dev_library::enabled()
                        .then(|| std::env::var_os("CAA_WRITER_DEV_RESOURCES"))
                        .flatten();
                    if let Some(dir) = external {
                        let root = std::path::PathBuf::from(dir);
                        if !root.is_absolute()
                            || !root.join("dictionaries/it-core.json").is_file()
                            || !root.join("library/manifest.json").is_file()
                        {
                            return Err("Risorse di sviluppo incomplete o percorso non assoluto".into());
                        }
                        root.canonicalize()?
                    } else {
                        paths::AppPaths::resolve_resources(resource_dir.as_deref(), exe_dir.as_deref())
                    }
                }
            };
            let app_paths = paths::AppPaths::new(data_dir, resources);

            match engine::Engine::new(app_paths) {
                Ok(engine) => {
                    for warning in &engine.startup_warnings {
                        eprintln!("[caa-writer] {warning}");
                    }
                    let data_dir = engine.paths.data_dir.clone();
                    let resources_dir = engine.paths.resources_dir.clone();
                    app.manage(engine);
                    // Bridge locale per CLI e MCP. Se non parte, l'app resta
                    // utilizzabile: i client continueranno in headless.
                    match automation::bridge::BridgeServer::start(
                        app.handle().clone(),
                        data_dir,
                        resources_dir,
                    ) {
                        Ok(bridge) => {
                            eprintln!(
                                "[caa-writer] bridge di automazione su {} (pid {})",
                                bridge.descriptor().url,
                                bridge.descriptor().pid
                            );
                            app.manage(bridge);
                        }
                        Err(error) => eprintln!("[caa-writer] bridge non avviato: {error}"),
                    }
                    Ok(())
                }
                Err(err) => {
                    eprintln!("[caa-writer] avvio non riuscito: {err}");
                    Err(Box::new(std::io::Error::other(err)))
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::print_window,
            commands::decision_status,
            commands::decision_classify,
            commands::decision_warmup,
            commands::decision_model_install,
            commands::decision_model_remove,
            commands::decision_model_verify,
            commands::symbolize_paragraph,
            commands::refine_paragraph,
            commands::cancel_refine,
            commands::search_symbols,
            commands::concept_alternatives,
            commands::set_preference,
            commands::delete_preference,
            commands::list_preferences,
            commands::set_document_override,
            commands::clear_document_override,
            commands::set_unit_state,
            commands::save_document,
            commands::remove_recovery_draft,
            commands::load_document,
            commands::document_stamp,
            commands::export_html,
            commands::export_docx,
            commands::export_attributions,
            commands::list_voices,
            commands::speak,
            commands::stop_speaking,
            commands::speech_active,
            commands::normalize_speech,
            commands::voice_status,
            commands::ai_status,
            commands::ai_chat,
            commands::online_autofill,
            commands::hydrate_symbols,
            commands::runtime_diagnostics,
            commands::document_validate,
            commands::document_render,
            commands::document_page_svgs,
            commands::document_design_preview,
            commands::document_apply,
            commands::generate_trace_sheet,
            commands::universal_from_plan,
            commands::document_html,
            commands::print_universal,
            commands::take_pending_open,
            commands::universal_import,
            commands::document_export,
            commands::universal_library,
            commands::library_catalog,
            commands::library_search,
            commands::library_by_ids,
            commands::library_preview,
            commands::library_validate,
            commands::library_packages_status,
            commands::library_packages_rollback,
            commands::library_package_update,
            commands::library_packages_update_all,
            commands::library_package_outline,
            commands::developer_library_status,
            commands::developer_library_validate,
            commands::developer_library_packages,
            commands::developer_library_open,
            commands::developer_library_preview,
            commands::developer_library_save,
            commands::developer_library_history,
            commands::developer_library_rollback,
            commands::developer_library_review,
            commands::developer_library_retired,
            commands::universal_open,
            commands::set_ai_config,
            commands::ai_models,
            commands::ai_install_model,
            commands::ai_install_status,
            commands::ai_cancel_model_install,
            commands::ai_remove_model,
            commands::ai_import_model,
            commands::ai_related_symbols,
            commands::ai_affinity_symbols,
            commands::resolve_missing_symbols,
            commands::ai_select_model,
            commands::ai_benchmark,
            commands::ai_run_tool,
            commands::translate_search_term,
            commands::story_create,
            commands::library_stats,
            commands::list_packs,
            commands::package_catalog,
            commands::download_start,
            commands::download_status,
            commands::download_reset,
            commands::package_set_library,
            commands::package_download,
            commands::package_remove,
            commands::check_updates,
            commands::open_repository_link,
            commands::list_templates,
            commands::plan_resource,
            commands::build_layout,
            commands::edit_layout,
            commands::interpret_document_prompt,
            commands::run_cli,
            commands::profiles_list,
            commands::profile_save,
            commands::drive_auth,
            commands::drive_sync,
            commands::profile_delete,
            commands::profile_set_active,
            commands::profile_active,
            commands::profile_boards,
            commands::profile_assign_board,
            commands::profile_remove_board,
            commands::boards_list,
            commands::board_build,
            commands::creator_pin_status,
            commands::creator_set_pin,
            commands::creator_verify_pin,
            commands::import_svg_symbol,
            commands::scan_pictograms,
            commands::import_pictograms,
            commands::import_image_symbol,
            commands::list_pictogram_collections,
            commands::rename_pictogram_collection,
            commands::delete_pictogram_collection,
            commands::delete_pictogram_symbols,
            commands::move_pictogram_symbols,
            commands::list_online_providers,
            commands::save_online_provider,
            commands::delete_online_provider,
            commands::ensure_online_symbols,
            commands::search_online_pictograms,
            commands::online_thumbnail,
            commands::save_online_pictogram,
            commands::english_alternatives,
            commands::hide_symbol,
            commands::import_document_text,
            commands::clear_history,
            commands::get_setting,
            commands::set_setting,
            commands::attributions,
            commands::suggest_symbols,
            commands::word_affinities,
            commands::common_symbols,
        ])
        .build(tauri::generate_context!())
        .expect("errore irreversibile nell'avvio di CAA Writer")
        .run(|app_handle, event| match event {
            // All'uscita si ferma `llama-server`: altrimenti il processo figlio
            // resta attivo e occupa RAM anche dopo la chiusura della finestra.
            tauri::RunEvent::Exit => {
                if let Some(bridge) = app_handle.try_state::<automation::bridge::BridgeServer>() {
                    bridge.shutdown();
                }
                if let Some(engine) = app_handle.try_state::<engine::Engine>() {
                    engine.shutdown();
                }
            }
            // Doppio clic su `.caadoc`/`.caaplay` (macOS): la finestra può
            // essere già aperta, quindi il percorso viene inviato al frontend.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Opened { urls } => {
                for url in urls {
                    if let Ok(path) = url.to_file_path() {
                        let value = path.to_string_lossy().to_string();
                        // Se il frontend non è ancora pronto, il percorso resta
                        // in attesa e viene letto al primo mount.
                        if let Some(pending) = app_handle.try_state::<PendingOpen>() {
                            if let Ok(mut slot) = pending.0.lock() {
                                *slot = Some(value.clone());
                            }
                        }
                        let _ = app_handle.emit("open-document", value);
                    }
                }
            }
            _ => {}
        });
}
