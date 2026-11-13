// Catalogue du ToolKit et libellés FR des enums.

export const TOOLS = [
  { id: 'unusedApps', title: 'Apps inutilisées', desc: (s) => `Les apps que vous n'avez pas ouvertes depuis plus de ${s.unusedDays} jours.`, empty: 'Toutes vos apps servent encore. Rien à proposer.' },
  { id: 'remains', title: "Restes d'apps", desc: () => 'Les fichiers laissés par des apps que vous avez déjà supprimées.', empty: "Aucun reste d'app supprimée." },
  { id: 'caches', title: 'Caches', desc: () => 'Des fichiers temporaires que les apps recréent quand elles en ont besoin.', empty: 'Aucun cache à nettoyer.' },
  { id: 'logs', title: 'Journaux', desc: () => "Les journaux d'activité et les rapports de plantage des apps.", empty: 'Aucun journal à nettoyer.' },
  { id: 'browsers', title: 'Navigateurs', desc: () => "Le cache et les données de navigation de Safari, Chrome et Firefox. L'historique n'est pas coché par défaut.", empty: 'Rien à nettoyer dans vos navigateurs.' },
  { id: 'installationFiles', title: "Fichiers d'installation", desc: () => 'Les images disque (.dmg) et paquets (.pkg) qui ont déjà servi.', empty: "Aucun fichier d'installation trouvé." },
  { id: 'mailDownloads', title: 'Pièces jointes Mail', desc: () => 'Les copies des pièces jointes que Mail garde quand vous les ouvrez. Les e-mails ne sont pas touchés.', empty: 'Aucune pièce jointe enregistrée.' },
  { id: 'screenshots', title: "Captures d'écran", desc: () => "Les captures et enregistrements d'écran qui s'accumulent sur le Bureau.", empty: "Aucune capture d'écran trouvée." },
  { id: 'unwantedFiles', title: 'Fichiers volumineux', desc: (s) => `Les fichiers de plus de ${Math.round(s.largeFileBytes / 1048576)} Mo dans votre dossier personnel. Rien n'est coché par défaut.`, empty: 'Aucun fichier volumineux trouvé.' },
  { id: 'xcodeJunk', title: 'Déchets Xcode', desc: () => 'DerivedData, anciennes archives, symboles d’appareils et caches des simulateurs.', empty: 'Aucun déchet Xcode. Bien rangé.' },
];

export const toolById = (id) => TOOLS.find((t) => t.id === id);

export const KIND_LABELS = {
  supportFiles: "Fichiers d'assistance",
  caches: 'Caches',
  preferences: 'Préférences',
  containers: 'Conteneurs',
  logs: 'Journaux',
  launchAgents: 'Agents de lancement',
  savedState: 'État sauvegardé',
  plugins: 'Plugins',
  receipts: 'Reçus',
  importantFiles: 'Fichiers importants',
  other: 'Autres',
};
export const KIND_ORDER = Object.keys(KIND_LABELS);

export const CATEGORY_LABELS = {
  archives: 'Archives',
  audios: 'Audio',
  movies: 'Vidéos',
  pictures: 'Images',
  documents: 'Documents',
  executables: 'Exécutables',
  packages: 'Paquets',
  other: 'Autres',
};

export const SOURCE_LABELS = {
  appStore: 'App Store',
  apple: 'Apple',
  utility: 'Utilitaire',
  user: 'Perso',
  other: 'Autre',
};

export const SOURCE_FILTERS = [
  { id: 'all', label: 'Toutes', test: () => true },
  { id: 'appStore', label: 'App Store', test: (a) => a.source === 'appStore' },
  { id: 'other', label: 'Autres', test: (a) => a.source === 'other' || a.source === 'user' },
  { id: 'apple', label: 'Apple', test: (a) => a.source === 'apple' },
  { id: 'utility', label: 'Utilitaires', test: (a) => a.source === 'utility' },
];

export const SORTS = [
  { id: 'name-asc', label: 'Nom A → Z' },
  { id: 'name-desc', label: 'Nom Z → A' },
  { id: 'size-desc', label: 'Plus lourdes' },
  { id: 'size-asc', label: 'Plus légères' },
  { id: 'used-desc', label: 'Ouvertes récemment' },
  { id: 'used-asc', label: 'Oubliées d’abord' },
];

export const PERIODS = [
  { id: 'all', label: 'Toutes les dates', test: () => true },
  { id: 'gt1y', label: "Plus d'un an", test: (age) => age > 365 },
  { id: '6to12', label: '6 à 12 mois', test: (age) => age > 182 && age <= 365 },
  { id: '1to6', label: '1 à 6 mois', test: (age) => age > 30 && age <= 182 },
  { id: 'lt1m', label: "Moins d'un mois", test: (age) => age <= 30 },
];
