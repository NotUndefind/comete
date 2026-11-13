//! Comète — cœur métier : inventaire des apps, fichiers restants,
//! outils de nettoyage, suppression et historique.
//!
//! Toutes les fonctions qui touchent le disque prennent des racines
//! explicites (`home`, dossiers d'apps) pour être testables en dossier temporaire.

pub mod apps;
pub mod fsutil;
pub mod history;
pub mod leftovers;
pub mod model;
pub mod process;
pub mod remove;
pub mod settings;
pub mod storage;
pub mod toolkit;

pub use model::*;
