# Fenêtre Réglages : cadre, liste des sections, recherche et pied de page,
# ainsi que le titre et la description des lignes de la page Général.

settings-title = Réglages
settings-search-placeholder = Rechercher dans les réglages
settings-sections-label = Sections des réglages
settings-sections = Sections
settings-results = Résultats
settings-search-empty = Aucun réglage ne correspond.
settings-search-result = { $section } › { $title }
settings-loading = Chargement des préférences…
settings-finishing = Finalisation des préférences avant la fermeture…
settings-saved = Toutes les modifications sont enregistrées.
settings-saved-cloud = Les champs de compte sont enregistrés avec Enregistrer ; la connexion et le retrait s'appliquent immédiatement.
settings-unsaved = Non enregistré : { $drafts } — enregistré à la fermeture de cette fenêtre
settings-draft-theme = thème
settings-draft-layout = disposition
settings-draft-sidebar = barre latérale
settings-save-now = Enregistrer
settings-reload = Recharger
settings-error-system-appearance = Appliquer l'apparence du système : { $error }
settings-source-herdr = Herdr
settings-source-herdr-ui = Sheprd
settings-saved-unreloaded = Enregistré ; impossible de recharger les préférences actuelles
settings-save-failed-reloaded = Échec de l'enregistrement ; préférences actuelles rechargées
settings-save-failed = Échec de l'enregistrement ; rechargez avant de modifier à nouveau
settings-saved-daemon-unqueued = Enregistré ; rechargement du démon non mis en file : { $error }
settings-error-save = Enregistrer les réglages : { $error }
settings-error-reload = Impossible de recharger les réglages ; préférences actuelles conservées : { $error }
settings-error-load-herdr = Charger les réglages Herdr : { $error }

## Contrôles partagés par les pages.

settings-shared-read-only = Les réglages Herdr sont en lecture seule sur cette plateforme.
settings-shared-unavailable = Les réglages Herdr sont indisponibles. Rechargez pour réessayer.
settings-use-herdr = Utiliser le réglage Herdr · { $value }
settings-on = Activé
settings-off = Désactivé
settings-position-top-left = En haut à gauche
settings-position-top-center = En haut au centre
settings-position-top-right = En haut à droite
settings-position-bottom-left = En bas à gauche
settings-position-bottom-center = En bas au centre
settings-position-bottom-right = En bas à droite
settings-number-range = { $min } à { $max }
settings-unit-percent = %
settings-unit-pixels = px
settings-unit-seconds = s
settings-swatch-none = aucune

## Panneaux principaux de la barre latérale des réglages.

settings-pane-appearance = Apparence
settings-pane-workspace = Espace de travail
settings-pane-agents = Agents et chat
settings-pane-code = Code et outils

## Navigation, filtres de recherche et aperçu.

settings-nav-back = Retour
settings-nav-forward = Avancer
settings-filter-all = Tous
settings-filter-modified = Modifiés
settings-filter-clear = Effacer le filtre
settings-search-open = Ouvrir
settings-search-results-count = { $count } réglages correspondants
settings-drill-typography = Typographie
settings-drill-surfaces = Surfaces et chrome
settings-drill-agents-more = Voix et raccourcis
settings-drill-ecosystem = Écosystème
settings-drill-cloud-providers = Fournisseurs cloud
settings-badge-on = { $count } activé(s)
settings-badge-live = En direct
settings-badge-off = Désactivé
settings-preview-title = Aperçu en direct
settings-preview-host = Ce Mac
settings-preview-workspace = Espace de travail
settings-preview-worktree = branche-feature
settings-preview-agent = Agent · en cours
settings-preview-terminal = Terminal prêt

## Pages et phrase sous le titre de chaque page.

settings-section-general = Général
settings-section-theme = Thème
settings-section-sidebar = Barre latérale
settings-section-indicators = Indicateurs
settings-section-fonts = Polices
settings-section-status-bar = Barre d'état
settings-section-tabs-and-panes = Onglets et volets
settings-section-chat = Chat
settings-section-code = Code
settings-section-notifications = Notifications
settings-section-sound = Son
settings-section-integrations = Intégrations
settings-section-plugins = Plugins
settings-section-providers = Fournisseurs
settings-section-cloud-devices = Appareils cloud
settings-section-machines = Machines virtuelles
settings-section-remote-control = Contrôle à distance
settings-section-labs = Labs
settings-section-configuration = Configuration
settings-lead-general = Langue, défilement, presse-papiers, worktrees et mises à jour.
settings-lead-theme = Survolez un thème pour l'essayer dans l'app ; cliquez pour le garder.
settings-lead-sidebar = Les changements s'appliquent immédiatement à toutes les fenêtres ouvertes.
settings-lead-indicators = Affichage de l'état des agents dans la barre latérale, les onglets et le rail replié. Working bouge toujours ; la réduction des animations l'immobilise.
settings-lead-fonts = Chaque police peut avoir sa propre famille et sa taille.
settings-lead-chat = Apparence des chats d'agents, emplacement de départ et présentation des blocs de code. Les boutons propres à chaque bloc continuent de modifier ce bloc seul.
settings-lead-status-bar = Quels éléments la barre du bas affiche, et avec quelle compacité.
settings-lead-code = Consultez le code et les diffs à côté de vos terminaux via un serveur Visual Studio Code.
settings-lead-integrations = Agents que Herdr peut lancer et suivre.
settings-lead-plugins = Affiche ce que vos plugins rapportent dans la barre latérale.
settings-lead-providers = Connectez-vous aux hébergeurs de code et services de revue : GitHub, GitLab, Azure DevOps, Greptile et vos propres relecteurs.
settings-lead-cloud-devices = Activez les fournisseurs cloud et configurez les comptes.
settings-lead-machines = Machines virtuelles qui tournent dans des onglets. Chacune continue avec son onglet fermé jusqu'à l'arrêt ou la suspension ; quitter l'enregistre ou l'éteint proprement.
settings-lead-remote-control = Permet à votre téléphone d'utiliser cet ordinateur : chats, terminaux et notifications, via votre réseau, Tailscale ou un relais. Fleet s'appuie dessus.
settings-lead-labs = Fonctionnalités expérimentales et développeur, séparées des réglages quotidiens.
settings-lead-configuration = Fichiers derrière ces réglages. Les modifications enregistrées sont rechargées automatiquement.

## Lignes de la page Général.

settings-general-language = Langue
settings-general-language-description = La langue affichée par Sheprd. Système suit l'ordre des langues préférées de votre système. Les textes sans traduction s'affichent en anglais.
settings-general-ports = Afficher les ports en écoute
settings-general-ports-description = Pastilles de port sur les espaces de travail avec un serveur de développement.
settings-general-checkpoints = Points de contrôle des tours d'agent
settings-general-checkpoints-description = Capture l'état du worktree après chaque tour d'agent.
settings-general-smooth-scroll = Défilement fluide
settings-general-smooth-scroll-description = Fait défiler l'historique du terminal entre les lignes ; désactivé, avance par lignes entières.
settings-general-xwayland = Onglets navigateur sous Wayland
settings-general-xwayland-description = Après redémarrage, toutes les fenêtres Sheprd utilisent XWayland. D'autres applications sur le même affichage X11 peuvent voir le contenu des fenêtres et enregistrer les frappes, y compris les mots de passe des terminaux.
settings-general-copy-on-select = Copier à la sélection
settings-general-copy-on-select-description = Désactivé : ⌘C / Ctrl-C copie la sélection en surbrillance.
settings-general-copied-toast = Notification de copie
settings-general-clipboard-position = Position de la notification
settings-general-merged-worktrees = Supprimer les worktrees des PR fusionnées
settings-general-merged-worktrees-description = Supprime un worktree lié propre et ferme son espace de travail une fois sa PR fusionnée. L'espace de travail focalisé demande d'abord.
settings-general-auto-pull = Récupérer automatiquement les changements Git distants
settings-general-auto-pull-description = Récupère les dépôts distants et avance la branche principale et les autres branches avec un upstream lorsqu'elles sont propres et inactives. Applique sans demander les commits poussés par quiconque ayant un accès en écriture à ces dépôts.
settings-general-browser-skill = Apprendre aux agents locaux à utiliser les onglets navigateur
settings-general-browser-skill-description = Installé dans ~/.claude et ~/.agents, maintenu à jour.
settings-general-launch-at-login = Lancer à la connexion
settings-general-launch-at-login-description = Ouvre Sheprd à l'ouverture de votre session.
settings-general-auto-update = Installer automatiquement les mises à jour
settings-general-auto-update-description = Télécharge, installe et redémarre Sheprd quand une nouvelle version est disponible. Les terminaux et agents continuent de tourner.
settings-general-auto-update-clis = Mettre à jour automatiquement les CLI d'agents
settings-general-auto-update-clis-description = Maintient à jour en arrière-plan les CLI d'agents de codage installées (comme Claude, Codex, Antigravity, OpenCode et Pi) pour que les nouveaux modèles apparaissent tout de suite.
settings-general-update-beta = Installer les versions bêta
settings-general-update-beta-description = Les bêtas sortent avant d'être promues en stables. Les désactiver ne rétrograde jamais ; les installations Homebrew se mettent à jour sur place tant que l'option est active.
