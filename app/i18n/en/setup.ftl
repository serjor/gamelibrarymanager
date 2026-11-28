# The text of the area "setup" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## The frame around each form

# Under the name of the application, at the top left.
setup-brand-tagline = Personal archive
# The heading of the box that says why the application can be trusted.
setup-trust-heading = Private by design
setup-back = Back
# $url is the address that the application refused to open.
setup-link-refused = Could not open { $url }: it is not a page that the application opens

## The step, above the title of the frame

setup-step-connect-store = Step 1 · Connect a store
setup-step-metadata = Optional provider · Metadata
setup-step-prices = Optional provider · Prices
setup-step-unlock = Before first use · Local security

## Words that more than one form uses

# The heading of the form of a store. $store is the name of the store.
setup-connect-heading = Connect { $store }
# A placeholder in a field: the length of the value. $count is a number.
setup-placeholder-characters = { $count } characters
# The names of the fields, as the page of the store or of Twitch names them.
setup-client-id = Client ID
setup-client-secret = Client secret
setup-save = Save
# The button while the application examines the values with the provider.
setup-examining = Examining…

## Steam

setup-steam-title = Bring your collection together
setup-steam-description = Connect one store to start your local game archive. You can add the other stores later.
setup-steam-trust = Your Steam API key stays on this computer. The application never asks for your Steam password.
setup-steam-key-label = Steam API key
setup-steam-id-label = Your 64-bit SteamID
setup-steam-connect = Connect
setup-steam-submitting = Examining the key…
setup-steam-intro = The key is yours and it does not leave this computer. And because it is yours, Steam lets you read your library even if your profile is private.
setup-steam-key-link = Get my key at steamcommunity.com
setup-steam-id-link = Find my SteamID

## GOG and Epic: the stores that open their own sign-in page

# $store is GOG or Epic.
setup-login-title = Add { $store } to the archive
# $store is GOG or Epic.
setup-login-trust = Your { $store } password stays on { $store }'s page. This application receives only the permission that { $store } gives back.
# The button. $store is GOG or Epic.
setup-login-submit = Sign in to { $store }
# The button while the window of the store is open.
setup-login-submitting = Waiting for you to sign in…
# $store is GOG or Epic.
setup-login-password = Your { $store } password does not come through here: the { $store } page will open for you to sign in on it, and this application receives only the permission that { $store } gives back.

## GOG

setup-gog-description = Use GOG's own sign-in page to bring another part of your collection into the local archive.
# "Client pair" is the Client ID and the Client secret.
setup-gog-client-pair = GOG does not let you register applications, thus the client pair of GOG Galaxy is necessary. It is not a key of yours and it is the same for all users; the application asks you for it so that it is not written inside the program.
setup-gog-client-link = Where to find the GOG Galaxy client pair

## Epic

setup-epic-description = Connect Epic through its launcher flow. You can switch this provider off later if its private API changes.
setup-epic-client-pair = Epic also does not let you register applications, thus the client pair of its own launcher is necessary. It is not a key of yours and it is the same for all users; the application asks you for it so that it is not written inside the program.
setup-epic-private-api = Epic publishes no library API: this uses the API of its launcher. If it stops operating one day, you can switch Epic off and the remainder of your library will stay unchanged.
setup-epic-client-link = Where to find the client pair of the Epic launcher

## IGDB

setup-igdb-title = Add richer game records
setup-igdb-description = IGDB can add covers and summaries to your local collection. The library works without it.
setup-igdb-trust = The Twitch credentials belong to you and stay on this computer. IGDB is optional and never blocks the library.
setup-igdb-heading = Metadata: IGDB
# The name of the field as the Twitch portal writes it.
setup-igdb-client-secret = Client Secret
setup-igdb-intro = An application of your own in the Twitch portal is necessary. It is free for non-commercial use. Without this the library operates in the same way, but the records keep the title of the store and have no cover.
# Above a list of three fields of the form of Twitch.
setup-igdb-portal-asks = When you register it, the portal will ask you for:
# The words "OAuth Redirect URL" and "http://localhost" are what the Twitch
# form shows: keep them as they are, the screen marks them.
setup-igdb-redirect = OAuth Redirect URL: write http://localhost. Their form makes it necessary, but this application never uses it: this application asks for the token with your credentials and with no redirect.
# Keep "Client Type", "Confidential" and "Client Secret" as the Twitch form
# writes them: the screen marks the first two.
setup-igdb-client-type = Client Type: Confidential. A public application does not give you a Client Secret.
# Keep "Name" as the Twitch form writes it: the screen marks it.
setup-igdb-name = Name: it is unique in all of Twitch, thus you can have to try more than one.
setup-igdb-twitch-link = Register my application in dev.twitch.tv

## IsThereAnyDeal (ITAD)

setup-itad-title = Bring price context to your wishlist
setup-itad-description = ITAD can show the best current price and the historical low for each wished-for game.
setup-itad-trust = The ITAD key stays on this computer. Prices are optional, so the wishlist remains available without them.
setup-itad-heading = Prices: IsThereAnyDeal
setup-itad-key-label = ITAD API key
setup-itad-country-label = Country
setup-itad-intro = It gives a price to your wishlist: what each store asks today and the lowest price that the game has had. Without this the list operates in the same way, only with no prices.
setup-itad-register = Register in ITAD, go to your applications and make one: the key appears there and it is free.
# Under the field "Country".
setup-itad-country-hint = A code of two letters. It decides which stores the search uses and the currency of the price.
setup-itad-link = Get my key at isthereanydeal.com

## The unlock screen: the encrypted store of secrets

# "The store" here is the encrypted file of secrets, not a game store.
setup-unlock-title = Unlock your local secret store
setup-unlock-description = Enter the passphrase that protects credentials on this machine.
setup-unlock-trust = The passphrase decrypts local credentials. It is never sent to a store and the application does not keep a copy.
setup-unlock-heading = Passphrase of the store
setup-unlock-text = This system has no keyring in which to keep the keys, thus they are encrypted in a file. If you lose this passphrase you must write the API keys again: the passphrase is kept in no place.
setup-unlock-field = Passphrase
setup-unlock-submit = Open the store
setup-unlock-submitting = Opening…
