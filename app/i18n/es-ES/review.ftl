# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## The head of the screen

review-title = Por revisar ({ $count })
review-summary =
    { $count ->
        [one] { $count } copia no está unida a ningún juego. Cuenta como tuya en cada respuesta hasta que la compruebes.
       *[other] { $count } copias no están unidas a ningún juego. Cuentan como tuyas en cada respuesta hasta que las compruebes.
    }
review-mode-one = Una a una
review-mode-all = Todas
review-link-refused = No se pudo abrir { $url }: no es una página que la aplicación abra

## The empty queue

review-empty-title = La cola de revisión está vacía
review-empty-text = No hay nada que revisar. Sincroniza una tienda o usa «Emparejar» cuando tengas fichas nuevas.

## "One at a time": one question about one copy

review-one-heading = ¿Es el mismo juego?
review-one-position = { $position } de { $total }
review-one-store-kicker = Tu biblioteca de { $store }
review-one-store-detail = Copia en { $store }
review-one-igdb-kicker = IGDB · el mejor de { $count }
review-one-year-unknown = año desconocido
review-one-other-candidate = el otro candidato es { $name }
review-one-other-candidate-year = el otro candidato es { $name } ({ $year })
review-one-igdb-unknown = IGDB no conoce este juego
review-one-neither-detail = «Ninguno» crea una ficha con el título de la tienda.
review-one-yes = Sí, es el mismo
review-one-other = Es el otro
review-one-neither = Ninguno
review-one-later = Luego — sigue contando como tuya
review-one-explanation = Los dos primeros botones escriben un enlace, como hace ahora la revisión. «Ninguno» crea una ficha con el título de la tienda. «Luego» no escribe nada.

## "One at a time": every copy was put for later

review-all-later-title = Todas las copias quedan para luego
review-all-later-text = Cuentan como tuyas en cada respuesta hasta que las compruebes. Vuelven cuando abres de nuevo «Revisión».
review-start-again = Empieza de nuevo

## "All": the table of the queue

review-group-ties-title = Puntuaciones iguales ({ $count })
review-group-ties-guidance = Los mejores candidatos tienen la misma puntuación. Casi siempre son la misma ficha repetida en IGDB o ediciones del mismo juego, pero no siempre: dos juegos distintos pueden tener el mismo nombre, y por eso la aplicación no decide sola. La portada y el año los distinguen.
review-group-singles-title = El resto ({ $count })
review-group-singles-guidance = Aquí un candidato gana con claridad, así que ya viene seleccionado. Revisa la columna «se emparejará con» y cambia lo que no sea correcto: no se escribe nada hasta que confirmes.
review-column-in-the-store = En la tienda
review-column-store = Tienda
review-column-will-match-with = Se emparejará con
review-column-year = Año
review-column-similarity = Similitud
review-column-other-records = Otras fichas de IGDB
review-not-chosen = sin elegir
review-no-candidates = IGDB no conoce este juego.
review-without-metadata = Ninguno: crea una ficha con el título de la tienda

## "All": the bar of the batch

review-confirm =
    { $count ->
        [one] Confirma { $count } emparejamiento
       *[other] Confirma { $count } emparejamientos
    }
review-confirming = Confirmando…
review-clear-selection = quita la selección
