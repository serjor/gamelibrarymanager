# The text of the area "wishlist" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## Device families

# A family of devices that is not PC, PlayStation, Xbox or Nintendo. The names
# of the brands are not translated.
wishlist-family-other = Other

## The bar of "On sale"

# The first sentence of the line at the top of "On sale". $count is the number
# of wishes.
wishlist-summary-wishes =
    { $count ->
        [one] 1 wish, sorted by what to do with it.
       *[other] { $count } wishes, sorted by what to do with them.
    }
# After the count, how old each source of data is, joined with " · ". $age is
# a relative age: "3 h ago", "yesterday", "not read yet".
wishlist-age-prices = Prices { $age }
wishlist-age-luna = Luna { $age }
wishlist-age-family = family { $age }
wishlist-search-placeholder = Search by title
wishlist-close-form = Close form
wishlist-add-wanted-game = Add wanted game
wishlist-reading-prices = Reading prices…
wishlist-update-prices = Update the prices
wishlist-no-itad-key = No prices: an ITAD key is necessary, and it is free.
wishlist-configure-itad = Configure ITAD
# $url is the address that the allow-list refused.
wishlist-link-refused = Could not open { $url }: it is not a page that the application opens

## The groups of "On sale": a title, and why its wishes are in it

wishlist-group-already-yours = You already have these
wishlist-group-already-yours-reason = You own them in another store. Remove them from that wishlist in the store.
wishlist-group-without-buying = Play it without buying
wishlist-group-without-buying-reason = Your Steam family can lend them, or Prime includes them on Luna. They can leave the list of what to buy.
wishlist-group-lowest-now = At its lowest price now
wishlist-group-lowest-now-reason = No price that IsThereAnyDeal has seen was lower, and the price is of today.
wishlist-group-discounted = Discounted, but it was lower before
wishlist-group-discounted-reason = A sale, not the best one.
wishlist-group-full-price = Full price
wishlist-group-full-price-reason = Sorted by the distance to their lowest price.
wishlist-group-no-price = No price
wishlist-group-no-price-reason = A wish for a console only, a game that IsThereAnyDeal does not know, or no ITAD key.
# The link that opens or closes a group that starts folded.
wishlist-group-show = Show
wishlist-group-hide = Hide

## A row of "On sale"

# $stores is a list of store identifiers: "steam · gog".
wishlist-store-wishlist = Store wishlist: { $stores }
# After the stores of the wishlist. $stores is a list: "epic, amazon".
wishlist-already-have-in = you already have it in { $stores }
wishlist-price-none = no price
# $cut is the discount in percent. $regular is the full price, with its
# currency.
wishlist-price-cut = −{ $cut }% of { $regular }
# $shop is the name of the shop with the lowest price.
wishlist-price-shop = at { $shop }
# $shops is the number of shops that sell the game, always more than one.
wishlist-price-shops = at { $shop } · { $shops } shops
# $low is the lowest price that IsThereAnyDeal has seen, with its currency.
wishlist-price-lowest-ever = lowest ever { $low }
# The verdict words under a price.
wishlist-verdict-lowest = Lowest price ever
# $was is the lower price that the game had before.
wishlist-verdict-wait = Wait · was { $was }
# A price older than one day. $age is a relative age: "3 days ago".
wishlist-verdict-old = read { $age }
wishlist-see-prices = See the prices ↗
# The buttons of a device of a wish that the user added by hand.
wishlist-device-save = Save
wishlist-device-cancel = Cancel
wishlist-device-edit = Edit
wishlist-device-remove = Remove

## When the list is empty

wishlist-empty-needs-matching = Records need matching
wishlist-empty-title = Wishlist is empty
# $copies is the number of wished-for copies that the stores gave. "Match" is
# the name of a button.
wishlist-empty-needs-matching-text = The stores gave { $copies } wished-for copies, but none of them has a record yet: this screen shows records, thus it is empty. Click "Match" and let it finish; then come back here.
wishlist-empty-text = There is no game in your wishlist. Add a wanted game for a device, or synchronise a store.
wishlist-no-match-title = No wish has this title
wishlist-no-match-text = The search reads the titles only.

## The form that adds a wish by hand

wishlist-form-heading = Add a wanted game
wishlist-form-intro = Choose a record to keep its notes, find a game in IGDB, or enter a new title.
wishlist-form-source = Game source
wishlist-form-source-library = In my library
wishlist-form-source-igdb = Search IGDB
wishlist-form-source-title = New title
wishlist-form-find-library-game = Find a library game
wishlist-form-game = Game
# The first choice of the list of records: it selects nothing.
wishlist-form-choose-game = Choose a game
wishlist-form-search-title = Search title
wishlist-form-search = Search
# "New title" is the name of a choice above.
wishlist-form-igdb-hint = Search IGDB, or choose New title if the game is absent.
wishlist-form-igdb-results = IGDB results
wishlist-form-game-title = Game title
wishlist-form-device-family = Device family
wishlist-form-model-required = Model (required)
wishlist-form-model-optional = Model (optional)
# The example in the field of the model when the family is "Other".
wishlist-form-model-placeholder-other = Device model
wishlist-form-error-no-game = Choose a game or enter a title.
# "Other" is the family of devices.
wishlist-form-error-no-model = Enter a model for Other.
wishlist-form-saving = Saving…
wishlist-form-submit = Add to wishlist
wishlist-form-cancel = Cancel

## The errors of the wishes by hand, as the form shows them

wishlist-error-invalid-igdb-id = invalid IGDB identifier
wishlist-error-igdb-game-gone = that IGDB game is no longer available
wishlist-error-game-gone = that game is no longer in the library
# $max is the largest number of characters.
wishlist-error-title-length = enter a game title of at most { $max } characters
wishlist-error-model-length = enter a device model of at most { $max } characters
wishlist-error-invalid-game-id = invalid game identifier
wishlist-error-invalid-wish-id = invalid wish identifier
wishlist-error-wish-gone = that wish is no longer in the library
wishlist-error-device-exists = that device is already in the wishlist

## The Luna catalogue, in Utilities

wishlist-luna-not-read = Luna catalogue not read yet
# $country is a country code: "ES". $when is a date and a time: "2026-08-15 13:46".
wishlist-luna-read = Luna catalogue of { $country }, read on { $when }
# Amazon gave the catalogue of $territory, not of the country $country that
# the user selected.
wishlist-luna-read-other-territory = Luna catalogue of { $territory }, read on { $when } (Amazon gave the catalogue of { $territory }, not of { $country }: it decides from your connection)

## The Steam family, in Utilities

wishlist-family-not-read = Steam Family not read yet
# $when is a date and a time: "2026-08-15 13:46".
wishlist-family-none = Steam says that you are in no family (read on { $when })
wishlist-family-games =
    { $count ->
        [one] { $count } game that your family can lend, read on { $when }
       *[other] { $count } games that your family can lend, read on { $when }
    }
# $read is one of the two messages above. $error says why the last
# synchronisation did not read the family.
wishlist-family-read-failed = { $read }. The last synchronisation did not read it: { $error }
