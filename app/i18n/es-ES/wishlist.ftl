# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## Device families

wishlist-family-other = Otro

## The bar of "On sale"

wishlist-summary-wishes =
    { $count ->
        [one] 1 deseo, ordenado según qué hacer con él.
       *[other] { $count } deseos, ordenados según qué hacer con cada uno.
    }
wishlist-age-prices = Precios { $age }
wishlist-age-luna = Luna { $age }
wishlist-age-family = familia { $age }
wishlist-search-placeholder = Busca por título
wishlist-close-form = Cierra el formulario
wishlist-add-wanted-game = Añade un juego deseado
wishlist-reading-prices = Leyendo precios…
wishlist-update-prices = Actualiza los precios
wishlist-no-itad-key = Sin precios: hace falta una clave de ITAD, y es gratis.
wishlist-configure-itad = Configura ITAD
wishlist-link-refused = No se pudo abrir { $url }: no es una página que la aplicación abra

## The groups of "On sale": a title, and why its wishes are in it

wishlist-group-already-yours = Ya los tienes
wishlist-group-already-yours-reason = Los tienes en otra tienda. Quítalos de esa lista de deseos en la tienda.
wishlist-group-without-buying = Juégalo sin comprarlo
wishlist-group-without-buying-reason = Tu familia de Steam puede prestártelos, o Prime los incluye en Luna. Pueden salir de la lista de lo que comprar.
wishlist-group-lowest-now = En su precio más bajo ahora
wishlist-group-lowest-now-reason = IsThereAnyDeal no ha visto ningún precio más bajo, y el precio es de hoy.
wishlist-group-discounted = Con descuento, pero estuvo más bajo
wishlist-group-discounted-reason = Una oferta, pero no la mejor.
wishlist-group-full-price = Precio completo
wishlist-group-full-price-reason = Ordenados por la distancia a su precio más bajo.
wishlist-group-no-price = Sin precio
wishlist-group-no-price-reason = Un deseo solo para consola, un juego que IsThereAnyDeal no conoce o no hay clave de ITAD.
wishlist-group-show = Muestra
wishlist-group-hide = Oculta

## A row of "On sale"

wishlist-store-wishlist = Lista de deseos de la tienda: { $stores }
wishlist-already-have-in = ya lo tienes en { $stores }
wishlist-price-none = sin precio
wishlist-price-cut = −{ $cut } % de { $regular }
wishlist-price-shop = en { $shop }
wishlist-price-shops = en { $shop } · { $shops } tiendas
wishlist-price-lowest-ever = mínimo histórico { $low }
wishlist-verdict-lowest = Mínimo histórico
wishlist-verdict-wait = Espera · estuvo a { $was }
wishlist-verdict-old = leído { $age }
wishlist-see-prices = Mira los precios ↗
wishlist-device-save = Guarda
wishlist-device-cancel = Cancela
wishlist-device-edit = Edita
wishlist-device-remove = Quita

## When the list is empty

wishlist-empty-needs-matching = Hay fichas por emparejar
wishlist-empty-title = La lista de deseos está vacía
wishlist-empty-needs-matching-text =
    { $copies ->
        [one] Las tiendas dieron 1 copia deseada, pero aún no tiene ficha: esta pantalla muestra fichas, así que está vacía. Pulsa «Emparejar», deja que termine y vuelve aquí.
       *[other] Las tiendas dieron { $copies } copias deseadas, pero ninguna tiene ficha aún: esta pantalla muestra fichas, así que está vacía. Pulsa «Emparejar», deja que termine y vuelve aquí.
    }
wishlist-empty-text = No hay ningún juego en tu lista de deseos. Añade un juego deseado para un dispositivo o sincroniza una tienda.
wishlist-no-match-title = Ningún deseo tiene este título
wishlist-no-match-text = La búsqueda solo lee los títulos.

## The form that adds a wish by hand

wishlist-form-heading = Añade un juego deseado
wishlist-form-intro = Elige una ficha para conservar sus notas, busca un juego en IGDB o escribe un título nuevo.
wishlist-form-source = Origen del juego
wishlist-form-source-library = En mi biblioteca
wishlist-form-source-igdb = Busca en IGDB
wishlist-form-source-title = Título nuevo
wishlist-form-find-library-game = Busca un juego de la biblioteca
wishlist-form-game = Juego
wishlist-form-choose-game = Elige un juego
wishlist-form-search-title = Título que buscar
wishlist-form-search = Busca
wishlist-form-igdb-hint = Busca en IGDB, o elige «Título nuevo» si el juego no está.
wishlist-form-igdb-results = Resultados de IGDB
wishlist-form-game-title = Título del juego
wishlist-form-device-family = Familia del dispositivo
wishlist-form-model-required = Modelo (obligatorio)
wishlist-form-model-optional = Modelo (opcional)
wishlist-form-model-placeholder-other = Modelo del dispositivo
wishlist-form-error-no-game = Elige un juego o escribe un título.
wishlist-form-error-no-model = Escribe un modelo para «Otro».
wishlist-form-saving = Guardando…
wishlist-form-submit = Añade a la lista de deseos
wishlist-form-cancel = Cancela

## The errors of the wishes by hand, as the form shows them

wishlist-error-invalid-igdb-id = identificador de IGDB no válido
wishlist-error-igdb-game-gone = ese juego de IGDB ya no está disponible
wishlist-error-game-gone = ese juego ya no está en la biblioteca
wishlist-error-title-length = escribe un título de juego de { $max } caracteres como máximo
wishlist-error-model-length = escribe un modelo de dispositivo de { $max } caracteres como máximo
wishlist-error-invalid-game-id = identificador de juego no válido
wishlist-error-invalid-wish-id = identificador de deseo no válido
wishlist-error-wish-gone = ese deseo ya no está en la biblioteca
wishlist-error-device-exists = ese dispositivo ya está en la lista de deseos

## The Luna catalogue, in Utilities

wishlist-luna-not-read = Catálogo de Luna aún sin leer
wishlist-luna-read = Catálogo de Luna de { $country }, leído el { $when }
wishlist-luna-read-other-territory = Catálogo de Luna de { $territory }, leído el { $when } (Amazon dio el catálogo de { $territory }, no el de { $country }: lo decide según tu conexión)

## The Steam family, in Utilities

wishlist-family-not-read = Familia de Steam aún sin leer
wishlist-family-none = Steam dice que no estás en ninguna familia (leído el { $when })
wishlist-family-games =
    { $count ->
        [one] { $count } juego que tu familia puede prestarte, leído el { $when }
       *[other] { $count } juegos que tu familia puede prestarte, leídos el { $when }
    }
wishlist-family-read-failed = { $read }. La última sincronización no la leyó: { $error }
