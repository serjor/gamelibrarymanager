# The text of the area "ask" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## The field of "Do I have it?"

ask-field-placeholder = Type the title of a game
ask-field-hint = Type a title before you buy. Enter answers, Escape clears.
# Ctrl L gives the focus to the field from any screen.
ask-field-shortcut = Ctrl L from any screen
ask-field-sources = Stores, wishlist, family, Luna — then IGDB and the prices on Enter.

## The list under the field

# The last row of the list. $text is what the user typed.
ask-list-network = Search IGDB and the prices for “{ $text }”
ask-list-network-keys = Enter on this row, or Ctrl Enter
# Where a row of the list comes from. $stores is a list of store names,
# joined with ", ".
ask-source-gone = No longer in a store
ask-source-library = In your library · { $stores }
ask-source-unchecked = Not checked · { $store }
ask-source-wishlist = In your wishlist
# $owners is the names of the members, joined with ", ", or "A member".
ask-source-family = Steam Family · { $owners }
ask-source-luna = On Luna

# The members of the Steam family that own a game, when Steam gives no names.
# It goes in the place of $owners in other messages.
ask-owners-a-member = A member

## The verdict: one word, in capitals on the card

ask-word-check-which-one = Check which one
ask-word-check = Check
ask-word-owned = You own it
ask-word-was-here = It was here
ask-word-borrow = Borrow it
ask-word-on-luna = On Luna
ask-word-wished = In your wishlist
ask-word-not-found = You do not have it
ask-word-not-found-yet = Not found — yet

## The line under the verdict

ask-headline-unchecked = A copy that is not checked can be this game. Until you check it, it counts as yours.
ask-headline-only-close = You own a game with a close name. It is a different game: check which one you are about to buy.
ask-headline-two-games = Two games have this name. You own one, maybe both.
ask-headline-owned = Yes — you have it.
ask-headline-owned-on = Yes — you have it on { $store }.
# Two stores or more. $count is the number of stores, $stores all of them but
# the last, joined with ", ", and $last the last one.
ask-headline-owned-times = Yes — you have it { $count } times on { $stores } and on { $last }.
ask-headline-was-here = It was in your library or your wishlist; no store lists it now.
# $owners is the names of the members, joined with ", ", or "A member".
ask-headline-borrow = You do not own it. { $owners } can lend it to you.
ask-headline-borrow-family = You do not own it. Your Steam family can lend it to you.
ask-headline-on-luna = You do not own it. Prime includes it on Luna: you can play it today.
ask-headline-wished = You do not own it. It is in your wishlist.
ask-headline-not-found = Not in your library, and nobody can lend it.
ask-headline-not-found-yet = The stores are read now, and a game that you bought last night is not in the data yet. This answer updates by itself when the read ends. Until then, it is not a “no”.

## The evidence: one line for each record, its parts joined with " · "

# $played is the time played, as "12 h".
ask-evidence-steam = Steam: { $played }
ask-evidence-no-hours = { $store }: no hours, { $store } does not publish them
ask-evidence-wished-on = wished on { $stores }
ask-evidence-by-hand = added by hand
ask-evidence-gone = no store lists it now

## The card

ask-card-reading = A synchronisation is in progress.
# A copy of the review queue. $store is the name of the store.
ask-card-unchecked = One copy is not checked: “{ $title }” in your { $store } library. It is not joined to a game yet. Until you check it, it counts as yours.
ask-card-check-now = Check it now
ask-card-family = Steam Family · { $owners }. Steam lends a game to one person at a time: if the owner plays it, you wait.
ask-card-steam-page = Steam page
ask-card-luna = On Luna · { $title }, in the catalogue that Prime includes. It can leave the catalogue at the end of a month.
# The button that opens the page of the game on Luna.
ask-card-luna-page = On Luna
# The heading above what is also true.
ask-card-also = Also
# The game that IGDB names. $name is the name and the year: "Hades (2020)".
ask-card-igdb-names = IGDB: { $name }
# Under each of two games of IGDB with the same name.
ask-card-pick-owned = You own it
ask-card-pick-not-owned = Not in your library
# $places is the list of each list that the answer looked in.
ask-card-looked-in = Looked in: { $places }
ask-card-open-record = Open the record
ask-card-add-wish = Add a wish by hand

## Where the answer looked, joined with " · "

ask-looked-in-library =
    { $unchecked ->
        [0]
            { $games ->
                [one] Your library (1 game)
               *[other] Your library ({ $games } games)
            }
        [one]
            { $games ->
                [one] Your library (1 game, 1 unchecked copy)
               *[other] Your library ({ $games } games, 1 unchecked copy)
            }
       *[other]
            { $games ->
                [one] Your library (1 game, { $unchecked } unchecked copies)
               *[other] Your library ({ $games } games, { $unchecked } unchecked copies)
            }
    }
ask-looked-in-wishlist =
    { $count ->
        [one] your wishlist (1 wish)
       *[other] your wishlist ({ $count } wishes)
    }
ask-looked-in-family =
    { $count ->
        [one] your Steam family (1 game)
       *[other] your Steam family ({ $count } games)
    }
ask-looked-in-luna =
    { $count ->
        [one] Luna (1 game)
       *[other] Luna ({ $count } games)
    }
ask-looked-in-luna-off = Luna (switched off)

## What is also true, below the verdict

ask-also-owned = You own it.
ask-also-owned-on = You own it on { $store }.
# $stores is all of the stores but the last, joined with ", ".
ask-also-owned-on-many = You own it on { $stores } and on { $last }.
ask-also-was-here = A record of it left every store.
ask-also-borrow = { $owners } of your Steam family can lend it.
ask-also-borrow-family = Your Steam family can lend it.
ask-also-on-luna = Prime includes it on Luna.
ask-also-wished = It is in your wishlist.
# A record with a close name. $title is its title.
ask-also-close-owned = { $title } has a close name: you own it. It is a different game.
ask-also-close-wished = { $title } has a close name: it is in your wishlist. It is a different game.
ask-also-close-was-here = { $title } has a close name: it was in your library. It is a different game.
ask-also-close-unchecked = “{ $title }” waits in Review as a wish: it has a close name.
ask-also-close-family = { $owners } of your Steam family owns { $title }. It is a different game.
ask-also-close-luna = { $title } is on Luna. It is a different game.

## The price line, its parts joined with " · "

# The kept price of a wish. $cut is the discount, a whole number.
ask-price-kept-at = { $price } at { $shop } · −{ $cut } %
ask-price-lowest-ever = lowest ever { $price }
# $age is how old the price is: "3 h ago".
ask-price-kept-age = kept { $age }
ask-price-no-shop = IsThereAnyDeal knows “{ $title }”, and no shop sells it now.
ask-price-today-at = { $price } today at { $shop }
ask-price-shops =
    { $count ->
        [one] 1 shop sells it
       *[other] { $count } shops sell it
    }
ask-price-itad-names = IsThereAnyDeal names it “{ $title }”
ask-price-asked-now = asked now, not kept
ask-price-unknown = IsThereAnyDeal does not know this game.
ask-price-verdict-lowest = Lowest price
ask-price-verdict-wait = Wait · was { $price }
ask-price-verdict-no-history = no history
ask-price-verdict-old = no word on an old price

## What the network did not answer

ask-note-igdb-not-asked = IGDB was not asked: no key
ask-note-prices-not-asked = the prices were not asked: no key
ask-note-both-not-asked = IGDB and the prices were not asked: no key
ask-note-asking-igdb = Asking IGDB…
# $error is the message of the error.
ask-note-igdb-failed = IGDB did not answer: { $error }
ask-note-asking-prices = Asking the prices…
ask-note-prices-failed = The prices did not answer: { $error }
# $notes is the notes above, joined with ". ".
ask-note-not-found = Not in your library, family or Luna. { $notes }

## The panel "Found by itself"

ask-found-heading = Found by itself
ask-found-hint = None of it needs you now.
ask-found-nothing = Nothing to do.
ask-found-lowest =
    { $count ->
        [one] One wish is at its lowest price ever
       *[other] { $count } wishes are at their lowest price ever
    }
ask-found-without-buying =
    { $count ->
        [one] One wish you can play without buying: the family or Luna
       *[other] { $count } wishes you can play without buying: the family or Luna
    }
ask-found-yours =
    { $count ->
        [one] One wish you already own
       *[other] { $count } wishes you already own
    }
ask-found-to-check =
    { $count ->
        [one] One copy is not checked yet
       *[other] { $count } copies are not checked yet
    }
ask-found-to-check-detail = They count as yours in every answer until you check them
# The buttons that open the screens "On sale" and "Review".
ask-found-on-sale = On sale
ask-found-review = Review

## The shelf "Lately on Steam"

ask-lately-heading = Lately on Steam
ask-lately-hint = By last play date on Steam, including borrowed games and games awaiting review.
ask-lately-owned = Owned
ask-lately-family = Steam Family
ask-lately-review = To review

## The facts of the record of a game

ask-fact-played = Played
ask-fact-last-played = Last played
ask-fact-time-to-beat = Time to beat
ask-fact-steam-family = Steam Family
ask-fact-price = Price
# $stores is the stores other than Steam, joined with ", ".
ask-fact-played-steam-only = Steam only. { $stores } publishes no hours.
ask-fact-no-data = No data
ask-fact-played-only-steam = Only Steam reports hours. "No data" is not "never played".
ask-fact-last-played-only-steam = Only Steam publishes the last time played
# $submissions says how many players sent a time.
ask-fact-time-to-beat-source = Main · extras · all. { $submissions }
ask-fact-not-known = Not known
ask-fact-time-to-beat-no-time = IGDB has no time for it
ask-fact-time-to-beat-no-identity = The record has no IGDB identity
ask-fact-switched-off = Switched off
ask-fact-family-a-member = A member can lend it
# $names is the names of the members, joined with ", ".
ask-fact-family-can-lend = { $names } can lend it
ask-fact-family-no-member = No member owns it
# $age is how old the list is: "yesterday", "3 h ago".
ask-fact-read = Read { $age }
ask-fact-luna-in = In the catalogue
ask-fact-luna-not-in = Not in the catalogue
ask-fact-not-asked = Not asked
ask-fact-price-owned = You own it: no price to watch
ask-fact-price-at = { $price } at { $shop }
ask-fact-price-source = IsThereAnyDeal, read { $age }
ask-fact-price-none = None
ask-fact-price-not-kept = No kept price: a wish for a console only, or no ITAD answer
ask-fact-price-ask = Ask "Do I have it?" for the price of today

## Time played

ask-hours = { $hours } h
ask-minutes = { $minutes } min
