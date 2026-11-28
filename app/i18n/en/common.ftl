# The text that more than one screen writes, and how this language writes a
# number. English is the source: each other language translates these
# messages. See TRANSLATING.md at the root of the repository.

## The language

# The name of this language, in this language. The selector of Utilities
# shows it.
language-name = English

## Numbers and money

# Between the units and the cents: 15.99
number-decimal-separator = .
# Between each group of three digits: 1,412
number-group-separator = ,
# The fewest digits before the first separator that make a group. 1 gives
# 1,412; 2 gives 1412 but 10,000.
number-group-minimum = 1

# A price with the symbol of its currency: €15.99
# $sign is "-" or nothing. $amount already has the separators.
money-with-symbol = { $sign }{ $symbol }{ $amount }
# A price in a currency with no known symbol: CHF 15.99
money-with-code = { $sign }{ $code }{" "}{ $amount }

## Counts

common-games =
    { $count ->
        [one] { $count } game
       *[other] { $count } games
    }

## Time played and lengths of time

# The time played of a game that no store says the user opened.
common-not-played = not played
# A length of time under one hour: the time played, a time to beat, an age.
common-duration-minutes = { $minutes } min
# A length of time in whole hours.
common-duration-hours = { $hours } h
# A time to beat to the nearest half hour: 22½ h is 22 hours and 30 minutes.
common-duration-hours-and-a-half = { $hours }½ h
# A length of time in whole days, as in "GOG not read for 26 days".
common-duration-days =
    { $days ->
        [one] 1 day
       *[other] { $days } days
    }

## Status of a game

common-status-backlog = Backlog
common-status-playing = Playing
common-status-finished = Finished
common-status-abandoned = Abandoned

## Time to beat

# The three durations, with the names that HowLongToBeat made common.
common-ttb-main-story = Main story
common-ttb-main-extras = Main + extras
common-ttb-completionist = Completionist
# The source of the durations, when no player count is known.
common-ttb-estimate = Estimate from IGDB
# $count is the number of players that reported a duration.
common-ttb-estimate-players =
    { $count ->
        [one] Estimate from IGDB · { $count } player
       *[other] Estimate from IGDB · { $count } players
    }

## Age of the data

# A source that is switched on and was never read.
common-age-not-read = not read yet
common-age-just-now = just now
common-age-minutes = { $minutes } min ago
common-age-hours = { $hours } h ago
common-age-yesterday = yesterday
# Two days or more.
common-age-days = { $days } days ago
# A source that is switched off, or that has nothing to read.
common-age-off = off

## The date line: "Library 3 h ago · Prices 3 h ago · Family yesterday · Luna off"

# $age is one of the ages above, as "3 h ago" or "off".
common-date-library = Library { $age }
common-date-prices = Prices { $age }
common-date-family = Family { $age }
common-date-luna = Luna { $age }
# $store is the name of a store. $duration is a length of time, as "26 days".
common-date-store-failed = { $store } not read for { $duration } · the last read failed
common-date-store-never-read = { $store } never read · the last read failed

## Why a synchronisation started by itself. It follows "Started by itself: ".

common-why-old-hours =
    { $hours ->
        [one] the library was 1 hour old
       *[other] the library was { $hours } hours old
    }
# Two days or more.
common-why-old-days =
    { $days ->
        [one] the library was 1 day old
       *[other] the library was { $days } days old
    }
common-why-old-never-read = a store was never read
common-why-old = the library is old

## The activity strip

common-activity-pass-stopped = The pass stopped. Work made to that point is kept; run it again to continue.
# An operation that gives no total yet.
common-activity-working = Working…
common-activity-sync-warnings = Synchronisation completed with warnings
common-activity-sync-complete = Synchronisation complete
# One account that failed. $store is the store, $reason is the error.
common-activity-failure = { $store }: { $reason }
common-activity-skipped = { $store } was skipped because its connector is switched off.
# $reason says why, as "the Steam sign in was closed".
common-activity-family-skipped = Steam Family was not updated: { $reason }. Its marks are the marks of the last read.
# $path is the file that the export wrote.
common-activity-exported = Written to { $path }
# $reason is one of the reasons of "Why a synchronisation started by itself".
common-activity-started-by-itself = Started by itself: { $reason }
# $stage is what the operation does now, as "Reading library". $percent is
# from 0 to 100.
common-activity-progress = { $stage } · { $done } of { $total } ({ $percent }%)
# What a synchronisation wrote. $removed is 0 when it removed no copy.
# $family is "lends" (the Steam family can lend $games games), "no-family"
# (Steam says that the user is in no family) or "none" (no part about the
# family).
common-activity-sync-summary =
    Synchronised { $owned } owned copies and { $wishlist } wished-for copies{ $removed ->
        [0] {""}
        [one] ; removed 1 copy
       *[other] ; removed { $removed } copies
    }{ $family ->
        [lends] ; your Steam family can lend { $games } games
        [no-family] ; Steam says that you are in no family
       *[none] {""}
    }.
# The strip shows the "Match" button beside it.
common-activity-unmatched =
    { $count ->
        [one] 1 new copy has no record yet, and the library does not show it until you match it.
       *[other] { $count } new copies have no record yet, and the library does not show them until you match them.
    }
# A store that failed with no error text.
common-activity-unknown-error = unknown error
# These two follow the name of the store, which the strip shows in bold.
common-activity-store-failed = could not synchronise: { $error }
common-activity-store-off = is switched off: it does not synchronise, and the data that it gave stays in the library.

## The operation in progress

common-operation-sync = Synchronising
common-operation-identity = Matching
common-operation-prices = Updating prices
common-operation-luna = Reading the Luna catalogue
common-operation-steam-family = Reading the Steam family
common-operation-disconnect = Disconnecting
common-operation-connector = Updating connector
common-operation-export-json = Exporting JSON
common-operation-export-csv = Exporting CSV
