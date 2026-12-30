# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## The field of "Do I have it?"

ask-field-placeholder = Escribe el título de un juego
ask-field-hint = Escribe un título antes de comprar. Intro responde, Escape borra.
ask-field-shortcut = Ctrl L desde cualquier pantalla
ask-field-sources = Tiendas, lista de deseos, familia, Luna — luego IGDB y los precios con Intro.

## The list under the field

ask-list-network = Buscar «{ $text }» en IGDB y en los precios
ask-list-network-keys = Intro en esta fila, o Ctrl Intro
ask-source-gone = Ya no está en ninguna tienda
ask-source-library = En tu biblioteca · { $stores }
ask-source-unchecked = Sin comprobar · { $store }
ask-source-wishlist = En tu lista de deseos
ask-source-family = Familia de Steam · { $owners }
ask-source-luna = En Luna

ask-owners-a-member = Un miembro

## The verdict: one word, in capitals on the card

ask-word-check-which-one = Comprueba cuál
ask-word-check = Compruébalo
ask-word-owned = Lo tienes
ask-word-was-here = Estuvo aquí
ask-word-borrow = Pídelo prestado
ask-word-on-luna = En Luna
ask-word-wished = En tu lista de deseos
ask-word-not-found = No lo tienes
ask-word-not-found-yet = No encontrado — aún

## The line under the verdict

ask-headline-unchecked = Una copia sin comprobar puede ser este juego. Hasta que la compruebes, cuenta como tuya.
ask-headline-only-close = Tienes un juego con un nombre parecido. Es otro juego: comprueba cuál vas a comprar.
ask-headline-two-games = Dos juegos tienen este nombre. Tienes uno, quizá los dos.
ask-headline-owned = Sí — lo tienes.
ask-headline-owned-on = Sí — lo tienes en { $store }.
ask-headline-owned-times = Sí — lo tienes { $count } veces: en { $stores } y en { $last }.
ask-headline-was-here = Estuvo en tu biblioteca o en tu lista de deseos; ninguna tienda lo tiene ahora.
ask-headline-borrow = No lo tienes. Te lo puede prestar: { $owners }.
ask-headline-borrow-family = No lo tienes. Tu familia de Steam te lo puede prestar.
ask-headline-on-luna = No lo tienes. Prime lo incluye en Luna: puedes jugarlo hoy.
ask-headline-wished = No lo tienes. Está en tu lista de deseos.
ask-headline-not-found = No está en tu biblioteca, y nadie te lo puede prestar.
ask-headline-not-found-yet = Ahora se leen las tiendas, y un juego que compraste anoche aún no está en los datos. Esta respuesta se actualiza sola cuando acabe la lectura. Hasta entonces, no es un «no».

## The evidence: one line for each record, its parts joined with " · "

ask-evidence-steam = Steam: { $played }
ask-evidence-no-hours = { $store }: sin horas, { $store } no las publica
ask-evidence-wished-on = deseado en { $stores }
ask-evidence-by-hand = añadido a mano
ask-evidence-gone = ninguna tienda lo tiene ahora

## The card

ask-card-reading = Hay una sincronización en curso.
ask-card-unchecked = Hay una copia sin comprobar: «{ $title }» en tu biblioteca de { $store }. Aún no está unida a un juego. Hasta que la compruebes, cuenta como tuya.
ask-card-check-now = Compruébala ahora
ask-card-family = Familia de Steam · { $owners }. Steam presta un juego a una sola persona a la vez: si el dueño juega, esperas.
ask-card-steam-page = Página de Steam
ask-card-luna = En Luna · { $title }, en el catálogo que incluye Prime. Puede salir del catálogo a final de mes.
ask-card-luna-page = En Luna
ask-card-also = Además
ask-card-igdb-names = IGDB: { $name }
ask-card-pick-owned = Lo tienes
ask-card-pick-not-owned = No está en tu biblioteca
ask-card-looked-in = Dónde se buscó: { $places }
ask-card-open-record = Abrir la ficha
ask-card-add-wish = Añadir un deseo a mano

## Where the answer looked, joined with " · "

ask-looked-in-library =
    { $unchecked ->
        [0]
            { $games ->
                [one] Tu biblioteca (1 juego)
               *[other] Tu biblioteca ({ $games } juegos)
            }
        [one]
            { $games ->
                [one] Tu biblioteca (1 juego, 1 copia sin comprobar)
               *[other] Tu biblioteca ({ $games } juegos, 1 copia sin comprobar)
            }
       *[other]
            { $games ->
                [one] Tu biblioteca (1 juego, { $unchecked } copias sin comprobar)
               *[other] Tu biblioteca ({ $games } juegos, { $unchecked } copias sin comprobar)
            }
    }
ask-looked-in-wishlist =
    { $count ->
        [one] tu lista de deseos (1 deseo)
       *[other] tu lista de deseos ({ $count } deseos)
    }
ask-looked-in-family =
    { $count ->
        [one] tu familia de Steam (1 juego)
       *[other] tu familia de Steam ({ $count } juegos)
    }
ask-looked-in-luna =
    { $count ->
        [one] Luna (1 juego)
       *[other] Luna ({ $count } juegos)
    }
ask-looked-in-luna-off = Luna (desactivado)

## What is also true, below the verdict

ask-also-owned = Lo tienes.
ask-also-owned-on = Lo tienes en { $store }.
ask-also-owned-on-many = Lo tienes en { $stores } y en { $last }.
ask-also-was-here = Una ficha de este juego salió de todas las tiendas.
ask-also-borrow = Te lo puede prestar alguien de tu familia de Steam: { $owners }.
ask-also-borrow-family = Tu familia de Steam te lo puede prestar.
ask-also-on-luna = Prime lo incluye en Luna.
ask-also-wished = Está en tu lista de deseos.
ask-also-close-owned = { $title } tiene un nombre parecido: lo tienes. Es otro juego.
ask-also-close-wished = { $title } tiene un nombre parecido: está en tu lista de deseos. Es otro juego.
ask-also-close-was-here = { $title } tiene un nombre parecido: estuvo en tu biblioteca. Es otro juego.
ask-also-close-unchecked = «{ $title }» espera en Revisión como deseo: tiene un nombre parecido.
ask-also-close-family = En tu familia de Steam, { $owners } tiene { $title }. Es otro juego.
ask-also-close-luna = { $title } está en Luna. Es otro juego.

## The price line, its parts joined with " · "

ask-price-kept-at = { $price } en { $shop } · −{ $cut } %
ask-price-lowest-ever = mínimo histórico { $price }
ask-price-kept-age = guardado { $age }
ask-price-no-shop = IsThereAnyDeal conoce «{ $title }», y ninguna tienda lo vende ahora.
ask-price-today-at = { $price } hoy en { $shop }
ask-price-shops =
    { $count ->
        [one] 1 tienda lo vende
       *[other] { $count } tiendas lo venden
    }
ask-price-itad-names = IsThereAnyDeal lo llama «{ $title }»
ask-price-asked-now = consultado ahora, sin guardar
ask-price-unknown = IsThereAnyDeal no conoce este juego.
ask-price-verdict-lowest = Precio más bajo
ask-price-verdict-wait = Espera · estuvo a { $price }
ask-price-verdict-no-history = sin historial
ask-price-verdict-old = no se sabe de un precio anterior

## What the network did not answer

ask-note-igdb-not-asked = No se ha consultado IGDB: no hay clave
ask-note-prices-not-asked = No se han consultado los precios: no hay clave
ask-note-both-not-asked = No se han consultado IGDB ni los precios: no hay clave
ask-note-asking-igdb = Consultando IGDB…
ask-note-igdb-failed = IGDB no ha respondido: { $error }
ask-note-asking-prices = Consultando los precios…
ask-note-prices-failed = Los precios no han respondido: { $error }
ask-note-not-found = No está en tu biblioteca, tu familia ni Luna. { $notes }

## The panel "Found by itself"

ask-found-heading = Encontrado solo
ask-found-hint = Nada de esto te necesita ahora.
ask-found-nothing = Nada que hacer.
ask-found-lowest =
    { $count ->
        [one] Un deseo está a su precio más bajo
       *[other] { $count } deseos están a su precio más bajo
    }
ask-found-without-buying =
    { $count ->
        [one] Un deseo que puedes jugar sin comprar: la familia o Luna
       *[other] { $count } deseos que puedes jugar sin comprar: la familia o Luna
    }
ask-found-yours =
    { $count ->
        [one] Un deseo que ya tienes
       *[other] { $count } deseos que ya tienes
    }
ask-found-to-check =
    { $count ->
        [one] Una copia aún sin comprobar
       *[other] { $count } copias aún sin comprobar
    }
ask-found-to-check-detail = Cuentan como tuyas en cada respuesta hasta que las compruebes
ask-found-on-sale = En oferta
ask-found-review = Revisión

## The shelf "Lately on Steam"

ask-lately-heading = Últimamente en Steam
ask-lately-hint = Por fecha de última partida según Steam. Incluye los préstamos y los juegos pendientes de revisión.
ask-lately-owned = En propiedad
ask-lately-family = Steam Family
ask-lately-review = Por revisar

## The facts of the record of a game

ask-fact-played = Jugado
ask-fact-last-played = Última partida
ask-fact-time-to-beat = Duración
ask-fact-steam-family = Familia de Steam
ask-fact-price = Precio
ask-fact-played-steam-only = Solo Steam. { $stores } no publica horas.
ask-fact-no-data = Sin datos
ask-fact-played-only-steam = Solo Steam da las horas. «Sin datos» no es «nunca jugado».
ask-fact-last-played-only-steam = Solo Steam publica la última vez jugado
ask-fact-time-to-beat-source = Historia · extras · completo. { $submissions }
ask-fact-not-known = Se desconoce
ask-fact-time-to-beat-no-time = IGDB no tiene una duración
ask-fact-time-to-beat-no-identity = La ficha no tiene identidad de IGDB
ask-fact-switched-off = Desactivado
ask-fact-family-a-member = Un miembro te lo puede prestar
ask-fact-family-can-lend = Te lo puede prestar: { $names }
ask-fact-family-no-member = Ningún miembro lo tiene
ask-fact-read = Leído { $age }
ask-fact-luna-in = En el catálogo
ask-fact-luna-not-in = No está en el catálogo
ask-fact-not-asked = Sin consultar
ask-fact-price-owned = Lo tienes: no hay precio que vigilar
ask-fact-price-at = { $price } en { $shop }
ask-fact-price-source = IsThereAnyDeal, leído { $age }
ask-fact-price-none = Ninguno
ask-fact-price-not-kept = Sin precio guardado: un deseo solo para consola, o ITAD no respondió
ask-fact-price-ask = Pregunta en «¿Lo tengo?» por el precio de hoy

## Time played

ask-hours = { $hours } h
ask-minutes = { $minutes } min
