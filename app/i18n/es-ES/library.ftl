# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## What I have: the count at the top

library-summary-headline =
    { $games ->
        [one] { $games } juego
       *[other] { $games } juegos
    } en { $stores ->
        [one] { $stores } tienda
       *[other] { $stores } tiendas
    }.
library-summary-headline-twice =
    { $count ->
        [one] { $headline } 1 de ellos, repetido.
       *[other] { $headline } { $count } de ellos, repetidos.
    }
library-summary-detail = En Steam, jugados: { $played }; nunca: { $never } · sin horas de GOG o Epic: { $no_hours } · ya en ninguna tienda: { $gone }
library-showing = Mostrando { $count }
library-search-placeholder = Filtra estos títulos
library-view-wall = Muro
library-view-table = Tabla

## What I have: the empty card

library-empty-title = Tu biblioteca está vacía
library-empty-text = Sincroniza una tienda para traer a este archivo los juegos que tienes.
library-no-match-title = Ningún juego coincide con este filtro
library-no-match-text = Ningún juego cumple tu filtro.
library-no-match-hint = Cambia o quita un filtro para ver más juegos.
library-wishes-elsewhere =
    { $count ->
        [one] Aún no tienes ningún juego aquí. Tu deseo está en «En oferta».
       *[other] Aún no tienes ningún juego aquí. Tus { $count } deseos están en «En oferta».
    }

## What I have: the facets at the side

library-facet-store = Tienda
library-facet-played = Jugado · de Steam
library-facet-played-yes = Jugado
library-facet-played-never = Nunca jugado
library-facet-played-no-data = Sin datos
library-facet-played-hint = Solo Steam da las horas. «Sin datos» no es «nunca jugado».
library-facet-copies = Copias
library-facet-duplicates = En más de una tienda
library-facet-gone = Ya en ninguna tienda
library-facet-genre = Género
library-facet-marks = Tus marcas
library-facet-marked = Con estado, valoración o nota
library-filter-any-status = Cualquier estado
library-filter-not-marked = Sin marcar
library-filter-any-genre = Cualquier género

## What I have: the table and the wall

library-column-title = Título
library-column-year = Año
library-column-genre = Género
library-column-stores = Tiendas
library-column-hours = Horas
library-column-last = Última
library-column-status = Estado
library-column-rating = Valoración
library-table-minutes = { $minutes } min
library-table-hours = { $hours } h
library-not-in-a-store = En ninguna tienda

## What I have: the bar of the selection

library-bulk-selected =
    { $count ->
        [one] 1 seleccionado
       *[other] { $count } seleccionados
    }
library-bulk-hint = Actualiza juntas las fichas seleccionadas.
library-bulk-mark-as = Marca como
library-bulk-apply = Aplica
library-bulk-applying = Aplicando…
library-bulk-clear = quita la selección

## The game record

record-status-not-marked = Sin marcar
record-year-unknown = año desconocido
record-not-in-a-store = No lo tienes en ninguna tienda
record-owned-in = Lo tienes en: { $stores }
record-wished-in = Lo deseas en: { $stores }
record-wanted-for = Lo quieres para: { $devices }
record-close = cierra
record-gone = Ya en ninguna tienda
record-no-summary = Sin resumen: la ficha se hizo con el título de la tienda.
record-time-to-beat = Duración
record-time-to-beat-kept = IGDB no respondió ({ $reason }): estas son las últimas cifras guardadas.
record-time-to-beat-failed = Sin duración: IGDB no respondió ({ $reason }).

## The game record: your part

record-your-part = Tu parte · opcional
record-your-part-hint = El estado, la valoración y las notas son tuyos. Se quedan en la ficha y en la exportación.
record-your-part-empty = No has escrito nada aquí. Ninguna pantalla lo necesita.
record-your-part-open = Abre
record-status = Estado
record-rating = Valoración (1-10)
record-notes = Notas
record-rating-out-of-range = La valoración es un número del 1 al 10.
record-save = Guarda
record-saving = Guardando…

## The marks of a game: where you can play it with no purchase

record-on-luna = En Luna ↗
record-steam-family = Familia de Steam ↗
record-steam-family-owners = Familia de Steam · { $owners } ↗
record-link-refused = No se pudo abrir { $url }: no es una página que la aplicación abra
