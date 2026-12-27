//! R07a: simulazione locale, senza credenziali, rete o documenti degli utenti.
use caa_writer_lib::database::Database;
use caa_writer_lib::profiles::{get_profile, list_profiles, save_profile, Profile};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Remote {
    account: &'static str,
    profile: &'static str,
}

const A1: Remote = Remote { account: "A", profile: "P1" };
const A2: Remote = Remote { account: "A", profile: "P2" };
const B1: Remote = Remote { account: "B", profile: "P1" };

struct Simulation {
    db: Database,
    catalog: HashMap<Remote, &'static str>,
    links: HashMap<Remote, String>,
    files: HashMap<String, &'static str>,
    active: Option<Remote>,
    pending: Vec<Remote>,
    transfers: Vec<Remote>,
}

fn class(id: &str) -> Profile {
    serde_json::from_value(serde_json::json!({"id": id, "name": "Classe"})).unwrap()
}

impl Simulation {
    fn new() -> Self {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        save_profile(&db, &class("P1")).unwrap();
        Self {
            db,
            catalog: HashMap::from([(A1, "Agenda.caadoc"), (A2, "Merenda.caadoc"), (B1, "B.caadoc")]),
            links: HashMap::new(),
            files: HashMap::from([("P1".into(), "Lettura.caadoc")]),
            active: None,
            pending: vec![],
            transfers: vec![],
        }
    }

    fn choices(&self, account: &str) -> Vec<(Remote, String)> {
        self.catalog.iter().filter(|(key, _)| key.account == account)
            .map(|(key, file)| (*key, format!("Classe · {file}"))).collect()
    }

    fn recover(&mut self, account: &str, confirmed: Option<Remote>) -> Option<String> {
        let key = confirmed.filter(|k| k.account == account)?;
        let file = *self.catalog.get(&key)?;
        if let Some(id) = self.links.get(&key) {
            self.active = Some(key);
            return Some(id.clone());
        }
        let id = (1..).map(|n| format!("local-{n}"))
            .find(|id| get_profile(&self.db, id).unwrap().is_none())?;
        save_profile(&self.db, &class(&id)).unwrap();
        self.files.insert(id.clone(), file);
        self.links.insert(key, id.clone());
        self.transfers.push(key);
        self.active = Some(key);
        Some(id)
    }

    fn flush(&mut self) {
        let Some(active) = self.active else { return };
        self.pending.retain(|key| {
            if *key != active { return true; }
            self.transfers.push(*key);
            false
        });
    }
}

#[test]
fn cancelled_consent_transfers_nothing() {
    let mut s = Simulation::new();
    assert_eq!(s.recover("A", None), None);
    assert!(s.links.is_empty() && s.transfers.is_empty() && s.active.is_none());
}

#[test]
fn namesakes_have_distinct_previews() {
    let s = Simulation::new();
    let choices = s.choices("A");
    assert_eq!(choices.len(), 2);
    assert_ne!(choices[0].1, choices[1].1);
    assert!(choices.iter().all(|(key, _)| key.account == "A"));
}

#[test]
fn remote_id_collision_preserves_local_profile() {
    let mut s = Simulation::new();
    let id = s.recover("A", Some(A1)).unwrap();
    assert_eq!(s.files["P1"], "Lettura.caadoc");
    assert_eq!(s.files[&id], "Agenda.caadoc");
    assert_eq!(s.files.len(), 2);
    assert_eq!(list_profiles(&s.db).unwrap().len(), 2);
}

#[test]
fn repeated_recovery_is_idempotent() {
    let mut s = Simulation::new();
    let id = s.recover("A", Some(A1)).unwrap();
    assert_eq!(s.recover("A", Some(A1)), Some(id));
    assert_eq!(s.transfers, [A1]);
}

#[test]
fn disconnect_preserves_pending_changes() {
    let mut s = Simulation::new();
    let id = s.recover("A", Some(A1)).unwrap();
    s.files.insert(id.clone(), "Modifica locale.caadoc");
    s.pending.push(A1);
    s.active = None;
    s.flush();
    assert_eq!(s.files[&id], "Modifica locale.caadoc");
    assert_eq!(s.catalog[&A1], "Agenda.caadoc");
    assert_eq!(s.pending, [A1]);
    assert_eq!(s.transfers, [A1]);
}

#[test]
fn switching_accounts_never_retargets_queued_changes() {
    let mut s = Simulation::new();
    let first = s.recover("A", Some(A1)).unwrap();
    s.pending.push(A1);
    s.active = None;
    assert!(s.recover("B", Some(A1)).is_none());
    assert_ne!(s.recover("B", Some(B1)).unwrap(), first);
    s.pending.push(B1);
    s.flush();
    assert_eq!(s.pending, [A1]);
    assert_eq!(s.transfers, [A1, B1, B1]);
}
