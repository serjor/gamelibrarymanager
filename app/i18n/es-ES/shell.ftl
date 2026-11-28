# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## The rail: the places of the product

shell-tab-ask = ¿Lo tengo?
shell-tab-on-sale = En oferta
shell-tab-have = Lo que tengo
shell-tab-review = Revisión
shell-brand = Biblioteca de juegos
shell-brand-hint = Archivo personal
shell-open-utilities = Utilidades

## The rail: the ages of the data

shell-data-of = DATOS DE
shell-data-of-library = Biblioteca
shell-data-of-prices = Precios
shell-data-of-family = Familia

## The header of the workspace

shell-header-kicker = Espacio de la colección
shell-header-summary =
    { $games ->
        [one] { $games } ficha
       *[other] { $games } fichas
    } · { $owned ->
        [one] { $owned } copia en propiedad
       *[other] { $owned } copias en propiedad
    } · { $wishlist ->
        [one] { $wishlist } deseada
       *[other] { $wishlist } deseadas
    }
shell-header-summary-review =
    { $games ->
        [one] { $games } ficha
       *[other] { $games } fichas
    } · { $owned ->
        [one] { $owned } copia en propiedad
       *[other] { $owned } copias en propiedad
    } · { $wishlist ->
        [one] { $wishlist } deseada
       *[other] { $wishlist } deseadas
    } · { $review } por revisar

## The activity strip

shell-activity-in-progress = En curso
shell-cancel = Cancelar
shell-activity-pass-stopped = Pasada detenida
shell-activity-match = Emparejar
shell-activity-error = Error
shell-activity-export-complete = Exportación completa
shell-activity-dismiss = Descartar
shell-auto-prices-old = los precios tenían más de 12 horas
shell-stopped-sync = La sincronización se detuvo. Lo hecho hasta ahora se conserva; pulsa «Sincronizar» otra vez para continuar.
shell-stopped-matching = El emparejamiento se detuvo: { $reason }. Lo hecho hasta ahora se conserva; pulsa «Emparejar» otra vez para continuar desde ahí.
shell-stopped-prices = La actualización de precios se detuvo. Lo hecho hasta ahora se conserva; pulsa «Actualizar los precios» otra vez para continuar.
shell-luna-notice = No se pudo leer Luna ({ $error }). Se mantienen las marcas del último catálogo.
shell-wish-saved-summary-failed = El deseo se guardó, pero no se pudo actualizar el resumen: { $error }
shell-wish-saved-prices-failed = El deseo se guardó, pero no se pudieron actualizar los precios: { $error }

## The steps of a long operation, in the strip: "library · 4 of 10 (40%)"

shell-stage-library = biblioteca
shell-stage-joining = uniendo identificadores
shell-stage-matching = emparejando
shell-stage-steam-family = familia de Steam
shell-stage-time-to-beat = duración
shell-stage-grouping = agrupando por título
shell-stage-family = Familia de Steam
shell-stage-searching-itad = buscando en ITAD
shell-stage-prices = precios

## The questions that ask before they act

shell-confirm-disconnect = ¿Desconectar { $store }?
shell-confirm-disconnect-detail = Las fichas y tus notas se quedan en la biblioteca.
shell-confirm-disconnect-action = Desconectar
shell-confirm-luna-off = ¿Desactivar Luna?
shell-confirm-luna-off-detail = Las marcas de Luna desaparecen. Tu biblioteca y tus notas se quedan.
shell-confirm-switch-off = Desactivar
shell-confirm-family-off = ¿Desactivar Familia de Steam?
shell-confirm-family-off-detail = Las marcas de la familia desaparecen y la sesión de Steam sale de la aplicación. Tu biblioteca y tus notas se quedan.

## The export

shell-export-dialog-failed = no se pudo abrir el diálogo de guardar: { $error }

## The page before the library

shell-retry = Reintentar
shell-opening-library = Abriendo la biblioteca…
shell-start-local = Continuar con una lista de deseos manual
shell-start-with = o empieza con { $store }
shell-start-another = O empieza con otra tienda

## Utilities: the panel

utilities-kicker = Mantenimiento
utilities-title = Utilidades
utilities-close = cerrar
utilities-preferences-not-saved = La elección se aplica, pero no se pudo guardar para el próximo inicio: { $error }

## Utilities: the operations

utilities-operations-kicker = Cuidado de la colección
utilities-operations = Operaciones
utilities-records =
    { $count ->
        [one] { $count } ficha
       *[other] { $count } fichas
    }
utilities-sync = Sincronizar
utilities-sync-running = Sincronizando…
utilities-match = Emparejar
utilities-match-running = Emparejando…
utilities-operations-hint = «Sincronizar» lee las tiendas y después empareja las copias nuevas, para que aparezcan en la biblioteca. «Emparejar» vuelve a emparejar, solo.
utilities-auto-sync = Sincronizar y actualizar los precios cuando sean antiguos
utilities-auto-sync-hint = Al inicio y cada hora, cuando una tienda se leyó hace más de un día, las tiendas se sincronizan solas, después se emparejan las copias nuevas y después se actualizan los precios si tienen más de 12 horas. Ninguna ventana de inicio de sesión se abre sola. Luna se vuelve a leer tras un día, también con este interruptor desactivado.

## Utilities: the appearance

utilities-appearance-kicker = Interfaz
utilities-appearance = Apariencia
utilities-theme = Tema
utilities-theme-light = Claro
utilities-theme-dark = Oscuro
utilities-theme-system = Sistema
utilities-skin = Aspecto
utilities-skin-group-included = Incluidos
utilities-skin-group-folder = De la carpeta de aspectos
utilities-appearance-hint = «Sistema» sigue el tema del sistema operativo. Un aspecto cambia los colores, las fuentes y las esquinas, en los dos temas.
utilities-reload-skins = Recargar aspectos
utilities-open-skins = Abrir la carpeta de aspectos
utilities-skins-folder-hint = Pon un archivo de aspecto en { $folder } y recarga. SKINS.md, en el repositorio, explica el formato.

## Utilities: the language

utilities-language = Idioma
utilities-language-system = Sistema
utilities-language-hint = «Sistema» sigue el idioma del sistema operativo. Un idioma que no está completo muestra el resto en inglés.

## Utilities: the accounts

utilities-accounts-kicker = Acceso a las tiendas
utilities-accounts = Cuentas
utilities-accounts-connected =
    { $count ->
        [one] { $count } conectada
       *[other] { $count } conectadas
    }
utilities-no-account = No hay ninguna cuenta de tienda conectada.
utilities-not-synchronised = Aún sin sincronizar
utilities-last-synchronised = Última sincronización: { $date }
utilities-disconnect = Desconectar { $store }
utilities-connect = Conectar { $store }
utilities-add-store = Añadir una tienda

## Utilities: the providers

utilities-providers-kicker = Datos opcionales
utilities-providers = Proveedores
utilities-igdb = Metadatos de IGDB
utilities-configured = Configurado
utilities-igdb-missing = Sin configurar: los títulos no tienen portada
utilities-igdb-reconfigure = Reconfigurar IGDB
utilities-igdb-configure = Configurar IGDB
utilities-itad = Precios de IsThereAnyDeal
utilities-itad-missing = Sin configurar: no hay precios para la lista de deseos
utilities-itad-reconfigure = Reconfigurar ITAD
utilities-itad-configure = Configurar ITAD
utilities-luna-off-state = Desactivado: actívalo para marcar los juegos deseados que Prime ya incluye en Luna
utilities-country = País
utilities-luna-reading = Leyendo Luna…
utilities-luna-on = Activar Luna
utilities-luna-change = Cambiar a { $country }
utilities-luna-update = Actualizar Luna
utilities-luna-off = Desactivar Luna
utilities-luna-hint = Solo el catálogo incluido con Prime. Luna no necesita ninguna cuenta aquí.
utilities-family = Familia de Steam
utilities-family-off-state = Desactivado: actívalo para marcar los juegos deseados que tu familia de Steam puede prestarte
utilities-family-needs-steam = Conecta Steam primero: la familia es la de esa cuenta
utilities-family-reading = Leyendo la familia…
utilities-family-on = Activar Familia de Steam
utilities-family-off = Desactivar Familia de Steam
utilities-family-hint = Steam no acepta aquí la clave de la API, así que te pide iniciar sesión en la tienda de Steam, en la página de Steam. La sesión se queda en esta aplicación, como en un navegador, y solo lee tu familia en cada sincronización. Desactivarlo elimina la sesión.

## Utilities: the connectors

utilities-connectors-kicker = Estado de las tiendas
utilities-connectors = Conectores
utilities-connectors-all-normal = Todos los conectores de tiendas funcionan con normalidad.
utilities-connector-normal = Funciona con normalidad.
utilities-connector-off = Desactivado. Sus datos de la biblioteca siguen disponibles.
utilities-connector-switch-off = Desactivar { $store }
utilities-connector-switch-on = Activar { $store }

## Utilities: the export

utilities-export-kicker = Tu copia
utilities-export = Exportar la biblioteca
utilities-export-hint = Guarda una copia completa en JSON o un CSV con tu estado, tu valoración y tus notas.
utilities-export-json = Exportar JSON
utilities-export-json-running = Exportando JSON…
utilities-export-csv = Exportar CSV
utilities-export-csv-running = Exportando CSV…

## Skins: the notices under the selector

skin-refused-notice = { $file } no se aplica: { $message }
skin-warning-notice = { $file }: { $message }
skin-default-name = Predeterminado
skin-missing = El aspecto «{ $id }» no está en la carpeta de aspectos o no es válido. Se aplica el predeterminado hasta que vuelva.

## Skins: why a file of the skins folder is not read

skin-folder-make-failed = no se puede crear la carpeta de aspectos: { $error }
skin-folder-read-failed = no se puede leer la carpeta de aspectos: { $error }
skin-too-many-files = la carpeta tiene más de { $count } archivos: este no se lee
skin-file-read-failed = no se puede leer: { $error }
skin-file-is-link = es un enlace: pon el propio archivo en la carpeta
skin-file-not-file = no es un archivo
skin-file-too-large = tiene más de { $size } KB
skin-file-not-utf8 = no es texto UTF-8
skin-file-not-read = no se leyó

## Skins: why a skin is refused, in words for its author

skin-not-json = el archivo no es JSON
skin-not-object = el archivo no es un objeto JSON
skin-format-old = el formato 1 es el de una versión anterior, y el formato cambió: vuelve a escribir el aspecto en el formato { $format }. SKINS.md explica cómo
skin-format-unsupported = el formato { $found } no es compatible: esta versión lee el formato { $format }. Consulta SKINS.md
skin-bad-id = id debe tener de 1 a 40 caracteres: a–z, 0–9 y -
skin-included-id = el id «{ $id }» es el id de un aspecto incluido: dale un id distinto
skin-duplicate-id = el id «{ $id }» está en más de un archivo
skin-field-not-text = { $field } debe ser un texto
skin-field-too-long = { $field } tiene más de { $max } caracteres
skin-field-not-one-line = { $field } debe ser una sola línea de texto
skin-unknown-field = { $key } no es un campo del formato { $format }, y se ignora
skin-mode-missing = falta { $mode }: un aspecto define los dos modos
skin-mode-not-object = { $mode } debe ser un objeto
skin-unknown-token = { $mode }.{ $key } no es un token de esta versión, y se ignora
skin-colour-not-string = { $mode }.{ $key } debe ser un texto
skin-bad-colour = { $mode }.{ $key }: «{ $value }» no es un color #rrggbb ni #rrggbbaa
skin-fonts-not-object = fonts debe ser un objeto
skin-unknown-font-slot = fonts.{ $slot } no es un hueco de fuente, y se ignora
skin-font-not-bundled = fonts.{ $slot }: { $value } no es una familia de fuentes incluida
skin-radius-not-object = radius debe ser un objeto
skin-unknown-corner = radius.{ $size } no es una esquina, y se ignora
skin-radius-not-number = radius.{ $size }: { $value } no es un número de píxeles sin unidad
skin-radius-outside = radius.{ $size }: { $value } está fuera de { $min }–{ $max }
skin-background-not-opaque = { $mode } · background debe ser opaco
skin-token-missing = { $mode } · falta { $text } o { $on }
skin-low-contrast = { $mode } · { $text } sobre { $on } es { $ratio }:1, el mínimo es { $minimum }:1

## The store login windows

login-title-gog = Inicia sesión en GOG
login-title-epic = Inicia sesión en Epic
login-title-steam = Inicia sesión en Steam
login-no-answer = la ventana de inicio de sesión se cerró sin dar respuesta
login-no-program = no se encuentra este programa para abrir la ventana: { $error }
login-no-webview-folder = no se puede crear la carpeta de la vista web: { $error }
login-open-failed = no se pudo abrir la ventana de inicio de sesión: { $error }
login-no-output = la ventana de inicio de sesión no tiene salida
login-no-request = la ventana se inició sin una petición válida
login-no-webview-place = la ventana no tiene sitio para la vista web
login-no-code = { $store } abrió la página de autorización pero no devolvió ningún código. Inténtalo otra vez; si vuelve a ocurrir, { $store } ha cambiado su forma de autorizar y el conector necesita una actualización.
login-store-failed = no se pudo abrir el inicio de sesión de { $store }: { $reason }
login-cancelled = se canceló el inicio de sesión de { $store }
login-steam-signed-out = la sesión de la tienda de Steam caducó: pulsa «Sincronizar» en Utilidades para volver a iniciar sesión
login-steam-timed-out = la tienda de Steam no respondió en 30 segundos: la familia no se actualizó
login-steam-cancelled = la sincronización se canceló antes de la familia
login-steam-failed = no se pudo abrir la tienda de Steam: { $reason }
login-steam-no-token = Steam abrió la página del token de la tienda pero no devolvió ningún token. Inténtalo otra vez; si vuelve a ocurrir, Steam ha cambiado la página y la familia necesita una actualización.
login-forget-failed = no se pudo eliminar la sesión de Steam: { $reason }
login-forget-unexpected = no se pudo eliminar la sesión de Steam: la ventana respondió { $answer }
login-cookies-read-failed = no se pudieron leer las cookies de Steam: { $error }
login-cookie-remove-failed = no se pudo eliminar una cookie de Steam: { $error }

## Errors of the application

error-missing-credential = no hay credenciales guardadas para esta cuenta: vuelve a conectarla
error-missing-igdb = faltan las credenciales de IGDB: sin ellas no hay metadatos ni fichas unificadas
error-missing-itad = falta la clave de ITAD: sin ella no hay precios de los juegos deseados
error-unreadable-data = datos internos ilegibles: { $error }
error-busy = hay otra operación larga en curso: espera a que termine, o cancélala, y vuelve a intentarlo
error-no-connector = no hay ningún conector de { $store }
error-no-connector-for = no hay ningún conector para { $store }
error-no-account-ref = no hay ninguna cuenta de { $store } conectada con esa referencia
error-game-gone = ese juego ya no está en la biblioteca
error-bad-game-id = identificador de juego no válido
error-bad-country = el país debe ser un código de dos letras, como ES o DE
error-entry-gone = esa entrada ya no existe
error-bad-entry-id = identificador de entrada no válido
error-export-write = no se pudo escribir la exportación: { $error }
error-luna-country = Luna no funciona en { $country }, o nadie lo ha comprobado: elige uno de los países de la lista
error-luna-off = Luna está desactivado: elige tu país en Utilidades
error-luna-no-longer = Luna ya no se ofrece en { $country }: vuelve a elegir tu país
error-luna-empty = Luna dio un catálogo sin juegos: es probable que su página haya cambiado, y se mantiene el último catálogo
error-family-closed = se cerró el inicio de sesión de Steam: la familia sigue desactivada
error-family-closed-not-updated = se cerró el inicio de sesión de Steam: la familia no se actualizó
error-family-other-account = la tienda de Steam tiene iniciada la sesión con otra cuenta ({ $account }): desactiva y activa la familia, e inicia sesión con la cuenta conectada
error-family-switched-off = la familia se desactivó durante la sincronización
error-family-connector-off = el conector de Steam está desactivado: la familia no se actualizó
error-family-no-account = conecta una cuenta de Steam para leer su familia
error-family-refused = Steam no aceptó la sesión de la tienda: desactiva y activa la familia en Utilidades para volver a iniciar sesión
error-family-other = la familia de Steam: { $error }
