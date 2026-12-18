pub(crate) fn translation(en: &str) -> Option<(&'static str, &'static str)> {
    Some(match en {
        "Layout Editor" => ("Éditeur", "Editor de diseños"),
        "Visual Layout Editor" => ("Éditeur visuel de dispositions", "Editor visual de diseños"),
        "Layouts changed elsewhere. Reopen the editor." => (
            "Les dispositions ont été modifiées ailleurs. Rouvrez l’éditeur.",
            "Los diseños se han modificado en otro lugar. Vuelve a abrir el editor.",
        ),
        "Settings" => ("Paramètres", "Ajustes"),
        "Import…" => ("Importer…", "Importar…"),
        "Export…" => ("Exporter…", "Exportar…"),
        "About" => ("À propos", "Acerca de"),
        "+  New layout" => ("+  Nouvelle disposition", "+  Nuevo diseño"),
        "New layout" => ("Nouvelle disposition", "Nuevo diseño"),
        "Delete" => ("Supprimer", "Eliminar"),
        "Edit in window" => ("Modifier en fenêtre", "Editar en ventana"),
        "Edit in full screen" => ("Modifier en plein écran", "Editar a pantalla completa"),
        "Next display" => ("Écran suivant", "Siguiente pantalla"),
        "Reload" => ("Recharger", "Recargar"),
        "My layouts" | "Custom layouts" => ("Mes dispositions", "Mis diseños"),
        "Template" => ("Modèle", "Plantilla"),
        "Templates" => ("Modèles", "Plantillas"),
        "Basics" => ("Bases", "Básicos"),
        "5 designs  ·  Optional icon gap" => (
            "5 modèles  ·  Espace icônes facultatif",
            "5 modelos  ·  Hueco opcional para iconos",
        ),
        "4 designs  ·  0–4 px gap" => (
            "4 modèles  ·  Écart de 0 à 4 px",
            "4 modelos  ·  Separación de 0 a 4 px",
        ),
        "Window count" => ("Nombre de fenêtres", "Número de ventanas"),
        "Local" => ("Local", "Local"),
        "window" => ("fenêtre", "ventana"),
        "windows" => ("fenêtres", "ventanas"),
        "Display" => ("Écran", "Pantalla"),
        "Layout" => ("Disposition", "Diseño"),
        "Layout JSON" => ("Disposition JSON", "Diseño JSON"),
        "Import" => ("Import", "Importación"),
        "Import  ·  JSON" => ("Import  ·  JSON", "Importación  ·  JSON"),
        "Downloads" => ("Téléchargements", "Descargas"),
        "Solo" => ("Solo", "Individual"),
        "Cascade" => ("Cascade", "Cascada"),
        "Side by side" => ("Côte à côte", "En paralelo"),
        "Stacked" => ("Empilé", "Apilado"),
        "Mosaic" => ("Mosaïque", "Mosaico"),
        "Wide center" => ("Centre large", "Centro ancho"),
        "With icon gap" => ("Espace icônes", "Hueco para iconos"),
        "Notebook" => ("Carnet", "Cuaderno"),
        "Writing desk" => ("Bureau", "Escritorio"),
        "Reference" => ("Référence", "Consulta"),
        "Projector" => ("Projecteur", "Proyector"),
        "Proofreader" => ("Relecture", "Corrección"),
        "Console" => ("Console", "Consola"),
        "Drafting table" => ("Table à dessin", "Mesa de dibujo"),
        "Newsroom" => ("Rédaction", "Redacción"),
        "Cinema" => ("Cinéma", "Cine"),
        "Comparison" => ("Comparaison", "Comparación"),
        "Workbench" => ("Établi", "Banco de trabajo"),
        "Broadcast" => ("Diffusion", "Emisión"),
        "Double studio" => ("Double studio", "Doble estudio"),
        "Mixing desk" => ("Mixage", "Mesa de mezclas"),
        "Editing suite" => ("Montage", "Edición"),
        "Control room" => ("Régie", "Sala de control"),

        "Window" => ("Fenêtre", "Ventana"),
        "Ctrl+Enter" => ("Ctrl+Entrée", "Ctrl+Intro"),
        "Hide tools · F2" => ("Masquer · F2", "Ocultar · F2"),
        "Tools · F2" => ("Outils · F2", "Herramientas · F2"),
        "Window · F11" => ("Fenêtre · F11", "Ventana · F11"),
        "Full screen · F11" => ("Plein écran · F11", "Pantalla completa · F11"),
        "Review your draft before saving or applying it." => (
            "Vérifiez votre brouillon avant de l’enregistrer ou de l’appliquer.",
            "Revisa el borrador antes de guardarlo o aplicarlo.",
        ),
        "Open the tools and check the name, zone sizes and gap." => (
            "Ouvrez les outils et vérifiez le nom, la taille des zones et leur écart.",
            "Abre las herramientas y comprueba el nombre, el tamaño de las zonas y la separación.",
        ),
        "vertical" => ("vertical", "vertical"),
        "horizontal" => ("horizontal", "horizontal"),
        "and" => ("et", "y"),
        "None" => ("Aucun", "Ninguno"),
        "Icon gap" => ("Espace icônes", "Hueco iconos"),
        "Place two windows next to or above each other." => (
            "Placez deux fenêtres côte à côte ou l’une au-dessus de l’autre.",
            "Coloca dos ventanas juntas o una encima de otra.",
        ),
        "Choose two neighbouring windows. Drag the gold handle to move the gap." => (
            "Choisissez deux fenêtres voisines. Déplacez l’espace avec la poignée dorée.",
            "Elige dos ventanas contiguas. Arrastra el tirador dorado para mover el hueco.",
        ),
        "Width" => ("Largeur", "Ancho"),
        "Height" => ("Hauteur", "Alto"),
        "Name" => ("Nom", "Nombre"),
        "Undo" => ("Annuler", "Deshacer"),
        "Right-click on the canvas" => (
            "Clic droit sur la zone d’édition",
            "Clic derecho en el lienzo",
        ),
        "Redo" => ("Rétablir", "Rehacer"),
        "Transparency" => ("Transparence", "Transparencia"),
        "Right-click to undo" => ("Clic droit pour annuler", "Clic derecho para deshacer"),
        "Linked" => ("Liées", "Vinculadas"),
        "Free placement" => ("Placement libre", "Colocación libre"),
        "Gap" => ("Écart", "Separación"),
        "Screen px" => ("px écran", "px pantalla"),
        "Click to split  ·  Shift rotates  ·  Drag across zones to merge" => (
            "Clic pour scinder  ·  Maj pour pivoter  ·  Glisser pour fusionner",
            "Clic para dividir  ·  Mayús para girar  ·  Arrastra para unir",
        ),
        "zones · Merge" => ("zones · Fusionner", "zonas · Unir"),
        "Clear selection" => ("Désélectionner", "Quitar selección"),
        "Divider" => ("Séparateur", "Divisor"),
        "px · Drag the white handle" => (
            "px · Tirer la poignée blanche",
            "px · Arrastra el tirador blanco",
        ),
        "+ Window" => ("+ Fenêtre", "+ Ventana"),
        "Draw" => ("Tracer", "Dibujar"),
        "Remove" => ("Retirer", "Quitar"),
        "W" => ("L", "A"),
        "H" => ("H", "Al"),
        "Ctrl + arrows = 1 px" => ("Ctrl + flèches = 1 px", "Ctrl + flechas = 1 px"),
        "Drag to draw a new window." => (
            "Tracez une fenêtre en glissant.",
            "Arrastra para dibujar otra ventana.",
        ),
        "Check name, zones and gap." => (
            "Vérifiez le nom, les zones et l’écart.",
            "Comprueba el nombre, las zonas y la separación.",
        ),
        "Back to gallery" => ("Retour à la galerie", "Volver a la galería"),
        "Save and return to gallery" => ("Enregistrer et revenir", "Guardar y volver"),
        "Edit layout" => ("Modifier la disposition", "Editar diseño"),
        "Check the gap and window sizes." | "Check zone size and spacing." => (
            "Vérifiez l’écart et la taille des fenêtres.",
            "Comprueba la separación y el tamaño de las ventanas.",
        ),
        "Review the selected layout before applying it." => (
            "Vérifiez la disposition choisie avant de l’appliquer.",
            "Revisa el diseño seleccionado antes de aplicarlo.",
        ),
        "Apply layout" => ("Appliquer la disposition", "Aplicar diseño"),
        "Apply layout…" => ("Appliquer la disposition…", "Aplicar diseño…"),
        "OK also saves this edit locally." => (
            "OK enregistre aussi les modifications en local.",
            "OK también guarda los cambios en este equipo.",
        ),
        "Back to editor" => ("Retour à l’éditeur", "Volver al editor"),
        "Go back without applying · Esc" => {
            ("Revenir sans appliquer · Échap", "Volver sin aplicar · Esc")
        }
        "Check name and gap." => (
            "Vérifiez le nom et l’écart.",
            "Comprueba el nombre y la separación.",
        ),
        "Saved locally." => ("Enregistré en local.", "Guardado en este equipo."),
        "Close" => ("Fermer", "Cerrar"),
        "Keep editing" => ("Continuer à modifier", "Seguir editando"),
        "Export layout" => ("Exporter la disposition", "Exportar diseño"),
        "KWin Scripts / KZones / Layouts" => (
            "Scripts KWin / KZones / Dispositions",
            "Scripts de KWin / KZones / Diseños",
        ),
        "KWin Scripts / Magnetile / Layouts" => (
            "Scripts KWin / Magnetile / Dispositions",
            "Scripts de KWin / Magnetile / Diseños",
        ),
        "Use the KZones import in PlasmaZones." => (
            "Utilisez l’importation KZones dans PlasmaZones.",
            "Usa la importación de KZones en PlasmaZones.",
        ),
        "Only name, gap and geometry" => (
            "Nom, écart et géométrie uniquement",
            "Solo nombre, separación y geometría",
        ),
        "Additional data may include application names." => (
            "Les données supplémentaires peuvent inclure des noms d’applications.",
            "Los datos adicionales pueden incluir nombres de aplicaciones.",
        ),
        "Cancel" => ("Annuler", "Cancelar"),
        "Copy JSON" => ("Copier le JSON", "Copiar JSON"),
        "JSON copied." => ("JSON copié.", "JSON copiado."),
        "Save file…" => ("Enregistrer…", "Guardar archivo…"),
        "Layout exported." => ("Disposition exportée.", "Diseño exportado."),
        "Imported locally." => ("Importé en local.", "Importado en este equipo."),
        "Visual Layout Editor   ·   Rust   ·   MIT" => (
            "Éditeur visuel de dispositions   ·   Rust   ·   MIT",
            "Editor visual de diseños   ·   Rust   ·   MIT",
        ),
        "Built by S.F. WaveboSF and OpenAI Codex" => (
            "Développé par S.F. WaveboSF et OpenAI Codex",
            "Desarrollado por S.F. WaveboSF y OpenAI Codex",
        ),
        "Copy link" => ("Copier le lien", "Copiar enlace"),
        "Special thanks" => ("Remerciements", "Agradecimientos"),
        "Thank you to the Magnetile team for the original Visual Layout Editor and to gerritdevriese and the KZones team for window tiling in KDE Plasma." => {
            (
                "Merci à l’équipe de Magnetile pour l’éditeur visuel de dispositions d’origine, ainsi qu’à gerritdevriese et à l’équipe de KZones pour l’agencement des fenêtres dans KDE Plasma.",
                "Gracias al equipo de Magnetile por el editor visual de diseños original y a gerritdevriese y al equipo de KZones por la organización de ventanas en mosaico en KDE Plasma.",
            )
        }
        "Thanks to the TextureCraft team for inspiring our brushed metal finish and to the Rust team for the language and tools." => {
            (
                "Merci à l’équipe de TextureCraft pour l’inspiration de notre finition en métal brossé et à l’équipe de Rust pour le langage et les outils.",
                "Gracias al equipo de TextureCraft por inspirar nuestro acabado de metal cepillado y al equipo de Rust por el lenguaje y las herramientas.",
            )
        }
        "Magnetile and KZones retain their GPL-3.0 licenses." => (
            "Magnetile et KZones conservent leurs licences GPL-3.0.",
            "Magnetile y KZones conservan sus licencias GPL-3.0.",
        ),
        "MIT license" => ("Licence MIT", "Licencia MIT"),
        "Could not complete the operation" => {
            ("Échec de l’opération", "No se pudo completar la operación")
        }
        "Split, merge, move dividers" => (
            "Scinder, fusionner, déplacer les séparateurs",
            "Dividir, unir, mover divisores",
        ),
        "Place and resize windows" => ("Placer et redimensionner", "Colocar y redimensionar"),
        "Create layout" => ("Créer la disposition", "Crear diseño"),
        "Delete local layout?" => (
            "Supprimer la disposition locale ?",
            "¿Eliminar el diseño local?",
        ),
        "Discard changes?" => ("Ignorer les modifications ?", "¿Descartar los cambios?"),
        "Discard" => ("Ignorer", "Descartar"),
        "Select a regular file" => (
            "Choisissez un fichier ordinaire",
            "Selecciona un archivo normal",
        ),
        "File exceeds 1 MiB" => ("Le fichier dépasse 1 Mio", "El archivo supera 1 MiB"),
        "Check layout names and library size." => (
            "Vérifiez les noms et le nombre de dispositions.",
            "Comprueba los nombres y el número de diseños.",
        ),
        "Invalid grid dimensions" => (
            "Dimensions de grille invalides",
            "Dimensiones de cuadrícula no válidas",
        ),
        "Invalid layout JSON" => (
            "JSON de disposition invalide",
            "El JSON del diseño no es válido",
        ),
        "Invalid row count" => ("Nombre de lignes invalide", "Número de filas no válido"),
        "Invalid column count" => (
            "Nombre de colonnes invalide",
            "Número de columnas no válido",
        ),
        "Non-rectangular grid cell" => (
            "Cellule de grille non rectangulaire",
            "Celda de cuadrícula no rectangular",
        ),
        "Invalid canvas size" => (
            "Taille de la zone de travail invalide",
            "Tamaño del lienzo no válido",
        ),
        "Unsupported layout type" => (
            "Format de disposition non pris en charge",
            "Formato de diseño no compatible",
        ),
        "Invalid layout name, zone count or coordinates" => (
            "Nom, nombre de zones ou coordonnées invalides",
            "El nombre, el número de zonas o las coordenadas no son válidos",
        ),

        "Language" => ("Langue", "Idioma"),
        "Automatic" => ("Automatique", "Automático"),
        "Cannot save the language preference." => (
            "Impossible d’enregistrer la langue choisie.",
            "No se pudo guardar la preferencia de idioma.",
        ),
        "Cannot read the language preference." => (
            "Impossible de lire la langue choisie.",
            "No se pudo leer la preferencia de idioma.",
        ),
        "Plasma px" => ("px Plasma", "px de Plasma"),
        "Applying layout…" => ("Application de la disposition…", "Aplicando diseño…"),
        "KZones  ·  Default layout" => (
            "KZones  ·  Disposition par défaut",
            "KZones  ·  Diseño predeterminado",
        ),
        "KWin is unavailable. Use a KDE Plasma session with busctl and the KDE configuration tools." => {
            (
                "KWin est indisponible. Utilisez une session KDE Plasma avec busctl et les outils de configuration de KDE.",
                "KWin no está disponible. Usa una sesión de KDE Plasma con busctl y las herramientas de configuración de KDE.",
            )
        }
        "Open System Settings › Window Management › KWin Scripts." => (
            "Ouvrez Configuration du système › Gestion des fenêtres › Scripts KWin.",
            "Abre Preferencias del sistema › Gestión de ventanas › Guiones de KWin.",
        ),
        "OK backs up the current list, sets the KZones default and quits Tily_VLE. Open windows stay in place." => {
            (
                "OK sauvegarde la liste, définit la disposition par défaut dans KZones et ferme Tily_VLE. Les fenêtres restent en place.",
                "OK guarda una copia de la lista, fija el diseño predeterminado en KZones y cierra Tily_VLE. Las ventanas no se mueven.",
            )
        }
        "OK saves your first layout in KZones, reloads the script and quits Tily_VLE." => (
            "OK enregistre votre première disposition dans KZones, recharge le script et ferme Tily_VLE.",
            "OK guarda tu primer diseño en KZones, recarga el guion y cierra Tily_VLE.",
        ),
        "KZones is a separate KWin script. In KWin Scripts, choose Get New…, search for KZones and install it. Enable KZones and click Apply." => {
            (
                "KZones est un script KWin distinct. Dans Scripts KWin, choisissez « Obtenir de nouveaux… », recherchez KZones et installez-le. Activez KZones et cliquez sur Appliquer.",
                "KZones es un guion de KWin independiente. En Guiones de KWin, pulsa «Obtener nuevos…», busca KZones e instálalo. Actívalo y pulsa Aplicar.",
            )
        }
        "KZones is installed. Enable it under KWin Scripts and click Apply." => (
            "KZones est installé. Activez-le dans Scripts KWin et cliquez sur Appliquer.",
            "KZones está instalado. Actívalo en Guiones de KWin y pulsa Aplicar.",
        ),
        "Could not verify KZones. No settings were changed." => (
            "Échec de la vérification de KZones. Les réglages restent inchangés.",
            "No se ha podido verificar KZones. No se ha modificado ningún ajuste.",
        ),
        "When do zones appear?" => (
            "Quand les zones apparaissent-elles ?",
            "¿Cuándo aparecen las zonas?",
        ),
        "In KWin Scripts, open the settings for KZones." => (
            "Ouvrez les paramètres de KZones dans Scripts KWin.",
            "Abre los ajustes de KZones en Guiones de KWin.",
        ),
        "To show zones while dragging, turn on “Enable Zone Overlay” and select “I start moving a window” under “Show overlay when”." => {
            (
                "Pour afficher les zones pendant le déplacement, activez « Enable Zone Overlay » et choisissez « I start moving a window » sous « Show overlay when ».",
                "Para ver las zonas al arrastrar, activa «Enable Zone Overlay» y selecciona «I start moving a window» en «Show overlay when».",
            )
        }
        "“Enable Zone Selector” shows a separate layout picker at the top edge. Both options can be on." => {
            (
                "« Enable Zone Selector » affiche un sélecteur en haut de l’écran. Vous pouvez activer les deux options.",
                "«Enable Zone Selector» muestra un selector en el borde superior. Puedes activar ambas opciones.",
            )
        }
        "Open KWin Scripts" => ("Ouvrir les scripts KWin", "Abrir guiones de KWin"),
        "You can still edit, save and export layouts." => (
            "Vous pouvez toujours modifier, enregistrer et exporter vos dispositions.",
            "Puedes seguir editando, guardando y exportando diseños.",
        ),
        "Check again" => ("Vérifier à nouveau", "Volver a comprobar"),
        "KZones transfer interrupted" => (
            "Transfert vers KZones interrompu",
            "Transferencia a KZones interrumpida",
        ),
        "KZones reload timed out" => (
            "Délai de rechargement de KZones dépassé",
            "Se agotó el tiempo de recarga de KZones",
        ),
        "Layout too large" => ("Disposition trop volumineuse", "Diseño demasiado grande"),
        "KZones unload failed" => (
            "Échec du déchargement de KZones",
            "No se pudo descargar KZones de la memoria",
        ),
        "Invalid layout" => ("Disposition non valide", "Diseño no válido"),
        "Enable KZones in System Settings first." => (
            "Activez d’abord KZones dans la configuration du système.",
            "Primero activa KZones en las preferencias del sistema.",
        ),
        "KZones readback mismatch" => (
            "Les données relues dans KZones sont différentes",
            "Los datos leídos de KZones son distintos",
        ),
        "KZones verification failed" => (
            "Échec de la vérification de KZones",
            "Error al verificar KZones",
        ),
        "Previous layout restored." => (
            "Disposition précédente restaurée.",
            "Se restauró el diseño anterior.",
        ),
        "Rollback failed." => (
            "Échec de la restauration.",
            "No se pudo restaurar el diseño.",
        ),
        "Backup" => ("Sauvegarde", "Copia de seguridad"),
        "Package checksum mismatch." => (
            "Somme de contrôle du paquet incorrecte.",
            "La suma de comprobación del paquete no coincide.",
        ),
        "Could not unpack Tily_VLE." => (
            "Impossible de décompresser Tily_VLE.",
            "No se pudo descomprimir Tily_VLE.",
        ),
        "Run setup as a regular user." => (
            "Lancez l’installation avec un compte utilisateur ordinaire.",
            "Ejecuta el instalador como usuario normal.",
        ),
        "Unsupported path." => ("Chemin non pris en charge.", "Ruta no admitida."),
        "Cannot replace" => ("Impossible de remplacer", "No se puede sustituir"),
        "Setup is already running." => (
            "L’installation est déjà en cours.",
            "La instalación ya está en curso.",
        ),
        "Launch Tily_VLE" => ("Lancer Tily_VLE", "Abrir Tily_VLE"),
        "Update" => ("Mettre à jour", "Actualizar"),
        "Install" => ("Installer", "Instalar"),
        "Tily_VLE is ready" => ("Tily_VLE est prêt", "Tily_VLE está listo"),
        "Launch the editor here or open it later from the application menu." => (
            "Ouvrez l’éditeur ici ou plus tard depuis le menu des applications.",
            "Abre el editor aquí o más tarde desde el menú de aplicaciones.",
        ),
        "To apply layouts directly in KDE Plasma, install and enable KZones separately." => (
            "Pour appliquer les dispositions dans KDE Plasma, installez et activez KZones séparément.",
            "Para aplicar diseños en KDE Plasma, instala y activa KZones por separado.",
        ),
        "Update Tily_VLE" => ("Mettre à jour Tily_VLE", "Actualizar Tily_VLE"),
        "Install Tily_VLE" => ("Installer Tily_VLE", "Instalar Tily_VLE"),
        "Installs the app and its menu entry for your account only." => (
            "Installe l’application et son entrée de menu pour votre compte uniquement.",
            "Instala la aplicación y su entrada de menú solo para tu cuenta.",
        ),
        "Create or update desktop shortcut" => (
            "Créer ou actualiser le raccourci sur le bureau",
            "Crear o actualizar el acceso directo del escritorio",
        ),
        "Your layouts and KZones configuration stay unchanged." => (
            "Vos dispositions et vos réglages KZones restent inchangés.",
            "Se conservan tus diseños y la configuración de KZones.",
        ),
        _ => return None,
    })
}
