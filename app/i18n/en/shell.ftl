# The text of the area "shell" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## The rail: the places of the product

shell-tab-ask = Do I have it?
shell-tab-on-sale = On sale
shell-tab-have = What I have
shell-tab-review = Review
# The name of the product at the top of the rail, and on the page that opens
# the library.
shell-brand = Game library
shell-brand-hint = Personal archive
shell-open-utilities = Utilities

## The rail: the ages of the data

# A heading in capitals, above the four ages.
shell-data-of = DATA OF
shell-data-of-library = Library
shell-data-of-prices = Prices
shell-data-of-family = Family

## The header of the workspace

shell-header-kicker = Collection workspace
# The counts of the library, at the right of the header.
shell-header-summary =
    { $games ->
        [one] 1 record
       *[other] { $games } records
    } · { $owned ->
        [one] 1 owned copy
       *[other] { $owned } owned copies
    } · { $wishlist } wished for
# The same counts, when copies wait in the review queue.
shell-header-summary-review =
    { $games ->
        [one] 1 record
       *[other] { $games } records
    } · { $owned ->
        [one] 1 owned copy
       *[other] { $owned } owned copies
    } · { $wishlist } wished for · { $review } to review

## The activity strip

shell-activity-in-progress = In progress
shell-cancel = Cancel
shell-activity-pass-stopped = Pass stopped
shell-activity-match = Match
shell-activity-error = Error
shell-activity-export-complete = Export complete
shell-activity-dismiss = Dismiss
# Why an operation started by itself, in the strip.
shell-auto-prices-old = the prices were more than 12 hours old
# The quotes name a button of Utilities.
shell-stopped-sync = The synchronisation stopped. Work made to that point is kept; click "Synchronise" again to continue.
# $reason is why the matching stopped. The quotes name a button of Utilities.
shell-stopped-matching = The matching stopped: { $reason }. Work made to that point is kept; click "Match" again to continue from there.
# The quotes name a button of "On sale".
shell-stopped-prices = The price update stopped. Work made to that point is kept; click "Update the prices" again to continue.
# A hint on "On sale". $error is why Luna could not be read.
shell-luna-notice = Luna could not be read ({ $error }). The marks of the last catalogue stay.
shell-wish-saved-summary-failed = The wish was saved, but the summary could not be updated: { $error }
shell-wish-saved-prices-failed = The wish was saved, but prices could not be updated: { $error }

## The steps of a long operation, in the strip: "library · 4 of 10 (40%)"

shell-stage-library = library
shell-stage-joining = joining identifiers
shell-stage-matching = matching
shell-stage-steam-family = steam family
shell-stage-time-to-beat = time to beat
shell-stage-grouping = grouping by title
shell-stage-family = Steam family
shell-stage-searching-itad = searching in ITAD
shell-stage-prices = prices

## The questions that ask before they act

# $store is the name of a store.
shell-confirm-disconnect = Disconnect { $store }?
shell-confirm-disconnect-detail = The records and your notes stay in the library.
shell-confirm-disconnect-action = Disconnect
shell-confirm-luna-off = Switch Luna off?
shell-confirm-luna-off-detail = The Luna marks go. Your library and your notes stay.
shell-confirm-switch-off = Switch off
shell-confirm-family-off = Switch Steam Family off?
shell-confirm-family-off-detail = The family marks go and the Steam session leaves the application. Your library and your notes stay.

## The export

shell-export-dialog-failed = could not open the save dialog: { $error }

## The page before the library

shell-retry = Try again
shell-opening-library = Opening the library…
shell-start-local = Continue with a manual wishlist
# $store is the name of a store.
shell-start-with = or start with { $store }
shell-start-another = Or start with another store

## Utilities: the panel

utilities-kicker = Maintenance
utilities-title = Utilities
utilities-close = close
utilities-preferences-not-saved = The choice is applied, but it could not be kept for the next start: { $error }

## Utilities: the operations

utilities-operations-kicker = Collection upkeep
utilities-operations = Operations
utilities-records =
    { $count ->
        [one] 1 record
       *[other] { $count } records
    }
utilities-sync = Synchronise
utilities-sync-running = Synchronising…
utilities-match = Match
utilities-match-running = Matching…
utilities-operations-hint = Synchronise reads the stores and then matches the new copies, so that they appear in the library. Match runs the matching again alone.
utilities-auto-sync = Synchronise and update the prices when they are old
utilities-auto-sync-hint = At the start and each hour, when a store was read more than a day ago, the stores synchronise by themselves, then the new copies are matched, then the prices update if they are more than 12 hours old. No sign in window opens by itself. Luna is read again after a day, also with this switch off.

## Utilities: the appearance

utilities-appearance-kicker = Interface
utilities-appearance = Appearance
utilities-theme = Theme
utilities-theme-light = Light
utilities-theme-dark = Dark
utilities-theme-system = System
utilities-skin = Skin
# The two groups of the skin selector.
utilities-skin-group-included = Included
utilities-skin-group-folder = From the skins folder
utilities-appearance-hint = System follows the operating-system theme. A skin changes the colours, the fonts and the corners, in the two themes.
utilities-reload-skins = Reload skins
utilities-open-skins = Open skins folder
# $folder is the path of the skins folder.
utilities-skins-folder-hint = Put a skin file in { $folder }, then reload. SKINS.md in the repository gives the format.

## Utilities: the language

utilities-language = Language
# The first choice of the language selector: the language of the operating
# system.
utilities-language-system = System
utilities-language-hint = System follows the language of the operating system. A language that is not complete shows the rest in English.

## Utilities: the accounts

utilities-accounts-kicker = Store access
utilities-accounts = Accounts
utilities-accounts-connected = { $count } connected
utilities-no-account = No store account is connected.
utilities-not-synchronised = Not synchronised yet
# $date is a date and a time: 2026-08-15 14:30.
utilities-last-synchronised = Last synchronised { $date }
utilities-disconnect = Disconnect { $store }
utilities-connect = Connect { $store }
utilities-add-store = Add a store

## Utilities: the providers

utilities-providers-kicker = Optional data
utilities-providers = Providers
utilities-igdb = IGDB metadata
utilities-configured = Configured
utilities-igdb-missing = Not configured: titles have no cover art
utilities-igdb-reconfigure = Reconfigure IGDB
utilities-igdb-configure = Configure IGDB
utilities-itad = IsThereAnyDeal prices
utilities-itad-missing = Not configured: wishlist prices are unavailable
utilities-itad-reconfigure = Reconfigure ITAD
utilities-itad-configure = Configure ITAD
utilities-luna-off-state = Off: switch it on to mark the wished games that Prime already includes on Luna
utilities-country = Country
utilities-luna-reading = Reading Luna…
utilities-luna-on = Switch Luna on
# $country is a code of two letters: ES.
utilities-luna-change = Change to { $country }
utilities-luna-update = Update Luna
utilities-luna-off = Switch Luna off
utilities-luna-hint = Only the catalogue included with Prime. Luna needs no account here.
utilities-family = Steam Family
utilities-family-off-state = Switched off: switch it on to mark the wished games that your Steam family can lend you
utilities-family-needs-steam = Connect Steam first: the family is the family of that account
utilities-family-reading = Reading the family…
utilities-family-on = Switch Steam Family on
utilities-family-off = Switch Steam Family off
utilities-family-hint = Steam does not accept the API key here, thus it asks you to sign in to the Steam store, on the page of Steam. The session stays in this application, as in a browser, and only reads your family at each synchronisation. Switching it off removes the session.

## Utilities: the connectors

utilities-connectors-kicker = Store health
utilities-connectors = Connectors
utilities-connectors-all-normal = All store connectors are operating normally.
utilities-connector-normal = Operating normally.
utilities-connector-off = Switched off. Its library data stays available.
utilities-connector-switch-off = Switch { $store } off
utilities-connector-switch-on = Switch { $store } on

## Utilities: the export

utilities-export-kicker = Your copy
utilities-export = Export library
utilities-export-hint = Save a complete JSON copy or a CSV with your personal status, rating, and notes.
utilities-export-json = Export JSON
utilities-export-json-running = Exporting JSON…
utilities-export-csv = Export CSV
utilities-export-csv-running = Exporting CSV…

## Skins: the notices under the selector

# $file is the name of a file of the skins folder, and $message is why.
skin-refused-notice = { $file } is not applied: { $message }
skin-warning-notice = { $file }: { $message }
# The name of the skin of the program, in the skin selector.
skin-default-name = Default
# $id is the id that the skin file gives.
skin-missing = The skin "{ $id }" is not in the skins folder or is not valid. Default is applied until it comes back.

## Skins: why a file of the skins folder is not read

skin-folder-make-failed = cannot make the skins folder: { $error }
skin-folder-read-failed = cannot read the skins folder: { $error }
skin-too-many-files = the folder holds more than { $count } files: this one is not read
skin-file-read-failed = cannot read it: { $error }
skin-file-is-link = it is a link: put the file itself in the folder
skin-file-not-file = it is not a file
# $size is a number of kilobytes.
skin-file-too-large = it has more than { $size } KB
skin-file-not-utf8 = it is not UTF-8 text
skin-file-not-read = it was not read

## Skins: why a skin is refused, in words for its author
## The words in the code font of SKINS.md (light, dark, fonts, radius, id,
## name, format, the tokens) are the fields of the file: do not translate them.

skin-not-json = the file is not JSON
skin-not-object = the file is not a JSON object
skin-format-old = format 1 is the format of an older version, and the format changed: write the skin again in format { $format }. SKINS.md says how
# $found is the format that the file gives, and $format the one that this
# version reads.
skin-format-unsupported = format { $found } is not supported: this version reads format { $format }. See SKINS.md
skin-bad-id = id must be 1 to 40 characters: a–z, 0–9 and -
skin-included-id = the id "{ $id }" is the id of an included skin: give it a different id
skin-duplicate-id = the id "{ $id }" is in more than one file
# $field is a field of the file: name or author.
skin-field-not-text = { $field } must be a text
skin-field-too-long = { $field } has more than { $max } characters
skin-field-not-one-line = { $field } must be one line of text
skin-unknown-field = { $key } is not a field of format { $format }, and it is ignored
# $mode is light or dark.
skin-mode-missing = { $mode } is missing: a skin defines the two modes
skin-mode-not-object = { $mode } must be an object
skin-unknown-token = { $mode }.{ $key } is not a token of this version, and it is ignored
skin-colour-not-string = { $mode }.{ $key } must be a string
skin-bad-colour = { $mode }.{ $key }: "{ $value }" is not a #rrggbb or #rrggbbaa colour
skin-fonts-not-object = fonts must be an object
skin-unknown-font-slot = fonts.{ $slot } is not a font slot, and it is ignored
# $value is the value of the file, with its quotes if it is a text.
skin-font-not-bundled = fonts.{ $slot }: { $value } is not a bundled font family
skin-radius-not-object = radius must be an object
skin-unknown-corner = radius.{ $size } is not a corner, and it is ignored
skin-radius-not-number = radius.{ $size }: { $value } is not a number of pixels, with no unit
skin-radius-outside = radius.{ $size }: { $value } is outside { $min }–{ $max }
# $mode is light or dark; the other names are tokens.
skin-background-not-opaque = { $mode } · background must be opaque
skin-token-missing = { $mode } · { $text } or { $on } is missing
# $ratio and $minimum are contrast ratios: 3.21 and 4.5.
skin-low-contrast = { $mode } · { $text } on { $on } is { $ratio }:1, the minimum is { $minimum }:1

## The store login windows

# The title of the window. The page inside is of the store.
login-title-gog = Sign in to GOG
login-title-epic = Sign in to Epic
login-title-steam = Sign in to Steam
login-no-answer = the login window stopped and gave no answer
login-no-program = cannot find this program to open the window: { $error }
login-no-webview-folder = cannot make the folder of the web view: { $error }
login-open-failed = could not open the login window: { $error }
login-no-output = the login window has no output
login-no-request = the window was started with no valid request
login-no-webview-place = the window has no place for the web view
# $store is the name of a store.
login-no-code = { $store } opened the authorisation page but gave back no code. Try again; if this occurs again, { $store } has changed how it authorises and the connector needs an update.
login-store-failed = could not open the { $store } login: { $reason }
login-cancelled = the { $store } login was cancelled
login-steam-signed-out = the Steam store session expired: press Synchronise in Utilities to sign in again
login-steam-timed-out = the Steam store did not answer in 30 seconds: the family was not updated
login-steam-cancelled = the synchronisation was cancelled before the family
login-steam-failed = could not open the Steam store: { $reason }
login-steam-no-token = Steam opened the page of the store token but gave back no token. Try again; if this occurs again, Steam has changed the page and the family needs an update.
login-forget-failed = could not remove the session of Steam: { $reason }
# $answer is the name of what the window answered, for a report of a fault.
login-forget-unexpected = could not remove the session of Steam: the window answered { $answer }
login-cookies-read-failed = could not read the cookies of Steam: { $error }
login-cookie-remove-failed = could not remove a cookie of Steam: { $error }

## Errors of the application

error-missing-credential = there are no credentials kept for this account: connect it again
error-missing-igdb = the IGDB credentials are absent: without them there is no metadata and there are no unified records
error-missing-itad = the ITAD key is absent: without it there are no prices of the wished-for games
error-unreadable-data = unreadable internal data: { $error }
error-busy = another long operation is in progress: wait for it to end, or cancel it, and try again
# $store is the name of a store: Steam.
error-no-connector = there is no { $store } connector
# $store is the identifier of a store: steam.
error-no-connector-for = there is no connector for { $store }
error-no-account-ref = there is no connected { $store } account with that reference
error-game-gone = that game is no longer in the library
error-bad-game-id = invalid game identifier
error-bad-country = the country must be a code of two letters, such as ES or DE
error-entry-gone = that entry no longer exists
error-bad-entry-id = invalid entry identifier
error-export-write = could not write the export: { $error }
error-luna-country = Luna does not operate in { $country }, or nobody examined it: select one of the countries of the list
error-luna-off = Luna is switched off: select your country in Utilities
error-luna-no-longer = Luna is no longer offered for { $country }: select your country again
error-luna-empty = Luna gave a catalogue with no games: its page probably changed, and the last catalogue stays
error-family-closed = the Steam sign in was closed: the family stays switched off
error-family-closed-not-updated = the Steam sign in was closed: the family was not updated
# $account is the Steam identifier of the account that is signed in.
error-family-other-account = the Steam store is signed in with another account ({ $account }): switch the family off and on, and sign in with the connected account
error-family-switched-off = the family was switched off during the synchronisation
error-family-connector-off = the Steam connector is switched off: the family was not updated
error-family-no-account = connect a Steam account to read its family
error-family-refused = Steam did not accept the store session: switch the family off and on in Utilities to sign in again
error-family-other = the Steam family: { $error }
