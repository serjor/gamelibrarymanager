# The text of the area "library" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## What I have: the count at the top

# The first sentence of the count. $games is the number of owned records,
# $stores the number of stores that hold them.
library-summary-headline =
    { $games ->
        [one] { $games } game
       *[other] { $games } games
    } in { $stores ->
        [one] { $stores } store
       *[other] { $stores } stores
    }.
# The count when some games are owned in more than one store. $headline is
# the message library-summary-headline; $count is the games owned two times.
library-summary-headline-twice = { $headline } { $count } of them two times.
# The line below the count. Each variable is a number of games.
library-summary-detail = On Steam { $played } played, { $never } never · { $no_hours } with no hours from GOG or Epic · { $gone } no longer in a store
# How many games the filter shows, beside the search.
library-showing = Showing { $count }
library-search-placeholder = Filter these titles
# The two buttons of the view mode: the covers, or the table.
library-view-wall = Wall
library-view-table = Table

## What I have: the empty card

library-empty-title = Your library is empty
library-empty-text = Synchronise a store to bring your owned games into this archive.
library-no-match-title = No games match this filter
library-no-match-text = No game agrees with your filter.
library-no-match-hint = Change or clear a filter to see more games.
# The library has wishes and no owned game. "On sale" is the name of a screen.
library-wishes-elsewhere =
    { $count ->
        [one] You own no game here yet. Your 1 wish is in "On sale".
       *[other] You own no game here yet. Your { $count } wishes are in "On sale".
    }

## What I have: the facets at the side

# The headings of the facets. The screen writes them in capital letters.
library-facet-store = Store
library-facet-played = Played · from Steam
library-facet-played-yes = Played
library-facet-played-never = Never played
library-facet-played-no-data = No data
library-facet-played-hint = Only Steam reports hours. "No data" is not "never played".
library-facet-copies = Copies
library-facet-duplicates = In more than one store
library-facet-gone = No longer in a store
library-facet-genre = Genre
library-facet-marks = Your marks
library-facet-marked = With a status, a rating or a note
# The first choice of the status filter: no filter.
library-filter-any-status = Any status
# A choice of the status filter: the games with no status.
library-filter-not-marked = Not marked
# The first choice of the genre filter: no filter.
library-filter-any-genre = Any genre

## What I have: the table and the wall

# The headers of the columns. The table writes them in capital letters, and
# the columns are narrow.
library-column-title = Title
library-column-year = Year
library-column-genre = Genre
library-column-stores = Stores
library-column-hours = Hours
# The year in which the game was last played.
library-column-last = Last
library-column-status = Status
library-column-rating = Rating
# The time played in a cell of the table.
library-table-minutes = { $minutes } min
library-table-hours = { $hours } h
# The mark of a game that left every store, in a row or below a cover.
library-not-in-a-store = Not in a store

## What I have: the bar of the selection

library-bulk-selected = { $count } selected
library-bulk-hint = Update the selected records together.
# Before the list of statuses.
library-bulk-mark-as = Mark as
library-bulk-apply = Apply
library-bulk-applying = Applying…
library-bulk-clear = clear selection

## The game record

# The first choice of the status of the record: no status.
record-status-not-marked = Not marked
# In the line below the title, in place of the year of release.
record-year-unknown = year unknown
# The line of the stores. $stores is a list of store identifiers.
record-not-in-a-store = You do not have it in a store
record-owned-in = Owned in: { $stores }
record-wished-in = Wished for in: { $stores }
# $devices is a list of the consoles or devices that the user wrote.
record-wanted-for = Wanted for: { $devices }
record-close = close
# The mark of a record that left every store.
record-gone = No longer in a store
record-no-summary = No summary: the record was made with the title of the store.
record-time-to-beat = Time to beat
# $reason is the error that the application received.
record-time-to-beat-kept = IGDB did not answer ({ $reason }): these are the last figures kept.
record-time-to-beat-failed = No time to beat: IGDB did not answer ({ $reason }).

## The game record: your part

# The heading of the folded box with the status, the rating and the notes.
record-your-part = Your part · optional
record-your-part-hint = The status, the rating and the notes are yours. They stay in the record and in the export.
record-your-part-empty = You wrote nothing here. No screen needs it.
record-your-part-open = Open
record-status = Status
record-rating = Rating (1-10)
record-notes = Notes
record-rating-out-of-range = The rating is a number from 1 to 10.
record-save = Save
record-saving = Saving…

## The marks of a game: where you can play it with no purchase

# The mark opens the page of the game on Luna.
record-on-luna = On Luna ↗
record-steam-family = Steam Family ↗
# $owners is the names of the members of the family who own the game.
record-steam-family-owners = Steam Family · { $owners } ↗
# The application did not open the address of a mark. $url is the address.
record-link-refused = Could not open { $url }: it is not a page that the application opens
