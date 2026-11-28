# Castellano (español de España). Ver TRANSLATING.md en la raíz del
# repositorio, con el glosario.

## The language

language-name = Español (España)

## Numbers and money

number-decimal-separator = ,
number-group-separator = .
number-group-minimum = 2

money-with-symbol = { $sign }{ $amount }{" "}{ $symbol }
money-with-code = { $sign }{ $amount }{" "}{ $code }

## Counts

common-games =
    { $count ->
        [one] { $count } juego
       *[other] { $count } juegos
    }

## Time played and lengths of time

common-not-played = sin jugar
common-duration-minutes = { $minutes } min
common-duration-hours = { $hours } h
common-duration-hours-and-a-half = { $hours },5 h
common-duration-days =
    { $days ->
        [one] 1 día
       *[other] { $days } días
    }

## Status of a game

common-status-backlog = Pendiente
common-status-playing = Jugando
common-status-finished = Terminado
common-status-abandoned = Abandonado

## Time to beat

common-ttb-main-story = Historia
common-ttb-main-extras = Historia + extras
common-ttb-completionist = Completo
common-ttb-estimate = Estimación de IGDB
common-ttb-estimate-players =
    { $count ->
        [one] Estimación de IGDB · { $count } jugador
       *[other] Estimación de IGDB · { $count } jugadores
    }

## Age of the data

common-age-not-read = sin leer aún
common-age-just-now = ahora mismo
common-age-minutes = hace { $minutes } min
common-age-hours = hace { $hours } h
common-age-yesterday = ayer
common-age-days = hace { $days } días
common-age-off = sin activar

## The date line: "Library 3 h ago · Prices 3 h ago · Family yesterday · Luna off"

common-date-library = Biblioteca { $age }
common-date-prices = Precios { $age }
common-date-family = Familia { $age }
common-date-luna = Luna { $age }
common-date-store-failed = { $store } lleva { $duration } sin leerse · la última lectura falló
common-date-store-never-read = { $store } nunca se ha leído · la última lectura falló

## Why a synchronisation started by itself. It follows "Started by itself: ".

common-why-old-hours =
    { $hours ->
        [one] la biblioteca llevaba 1 hora sin sincronizarse
       *[other] la biblioteca llevaba { $hours } horas sin sincronizarse
    }
common-why-old-days =
    { $days ->
        [one] la biblioteca llevaba 1 día sin sincronizarse
       *[other] la biblioteca llevaba { $days } días sin sincronizarse
    }
common-why-old-never-read = una tienda no se había leído nunca
common-why-old = la biblioteca está desactualizada

## The activity strip

common-activity-pass-stopped = La pasada se detuvo. Lo hecho hasta ese punto se conserva; vuelve a ejecutarla para continuar.
common-activity-working = Trabajando…
common-activity-sync-warnings = Sincronización completada con avisos
common-activity-sync-complete = Sincronización completada
common-activity-failure = { $store }: { $reason }
common-activity-skipped = { $store } se omitió porque su conector está desactivado.
common-activity-family-skipped = La Familia de Steam no se actualizó: { $reason }. Sus marcas son las de la última lectura.
common-activity-exported = Guardado en { $path }
common-activity-started-by-itself = Se inició sola: { $reason }
common-activity-progress = { $stage } · { $done } de { $total } ({ $percent } %)
common-activity-sync-summary =
    Sincronizado: { $owned } en propiedad y { $wishlist } en la lista de deseos{ $removed ->
        [0] {""}
        [one] ; eliminada 1 copia
       *[other] ; eliminadas { $removed } copias
    }{ $family ->
        [lends] ; tu familia de Steam puede prestar { $games ->
            [one] 1 juego
           *[other] { $games } juegos
        }
        [no-family] ; Steam dice que no estás en ninguna familia
       *[none] {""}
    }.
common-activity-unmatched =
    { $count ->
        [one] 1 copia nueva aún no tiene ficha y la biblioteca no la muestra hasta que la emparejes.
       *[other] { $count } copias nuevas aún no tienen ficha y la biblioteca no las muestra hasta que las emparejes.
    }
common-activity-unknown-error = error desconocido
common-activity-store-failed = no se pudo sincronizar: { $error }
common-activity-store-off = está desactivada: no se sincroniza y los datos que dio siguen en la biblioteca.

## The operation in progress

common-operation-sync = Sincronizando
common-operation-identity = Emparejando
common-operation-prices = Actualizando precios
common-operation-luna = Leyendo el catálogo de Luna
common-operation-steam-family = Leyendo la familia de Steam
common-operation-disconnect = Desconectando
common-operation-connector = Actualizando conector
common-operation-export-json = Exportando JSON
common-operation-export-csv = Exportando CSV
