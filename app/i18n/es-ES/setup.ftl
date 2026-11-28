# Castellano (español de España). Ver TRANSLATING.md y su glosario.

## The frame around each form

setup-brand-tagline = Archivo personal
setup-trust-heading = Privado por diseño
setup-back = Atrás
setup-link-refused = No se pudo abrir { $url }: no es una página que la aplicación abra

## The step, above the title of the frame

setup-step-connect-store = Paso 1 · Conecta una tienda
setup-step-metadata = Proveedor opcional · Metadatos
setup-step-prices = Proveedor opcional · Precios
setup-step-unlock = Antes del primer uso · Seguridad local

## Words that more than one form uses

setup-connect-heading = Conecta { $store }
setup-placeholder-characters = { $count } caracteres
setup-client-id = Client ID
setup-client-secret = Client secret
setup-save = Guarda
setup-examining = Comprobando…

## Steam

setup-steam-title = Reúne tu colección
setup-steam-description = Conecta una tienda para empezar tu archivo local de juegos. Puedes añadir las demás tiendas más tarde.
setup-steam-trust = Tu clave de API de Steam se queda en este ordenador. La aplicación nunca te pide tu contraseña de Steam.
setup-steam-key-label = Clave de API de Steam
setup-steam-id-label = Tu SteamID de 64 bits
setup-steam-connect = Conecta
setup-steam-submitting = Comprobando la clave…
setup-steam-intro = La clave es tuya y no sale de este ordenador. Y como es tuya, Steam te deja leer tu biblioteca aunque tu perfil sea privado.
setup-steam-key-link = Consigue tu clave en steamcommunity.com
setup-steam-id-link = Busca tu SteamID

## GOG and Epic: the stores that open their own sign-in page

setup-login-title = Añade { $store } al archivo
setup-login-trust = Tu contraseña de { $store } se queda en la página de { $store }. Esta aplicación solo recibe el permiso que { $store } le devuelve.
setup-login-submit = Inicia sesión en { $store }
setup-login-submitting = Esperando a que inicies sesión…
setup-login-password = Tu contraseña de { $store } no pasa por aquí: se abrirá la página de { $store } para que inicies sesión en ella, y esta aplicación solo recibe el permiso que { $store } le devuelve.

## GOG

setup-gog-description = Usa la propia página de inicio de sesión de GOG para traer otra parte de tu colección al archivo local.
setup-gog-client-pair = GOG no deja registrar aplicaciones, así que hace falta el par de cliente de GOG Galaxy (Client ID y Client secret). No es una clave tuya y es el mismo para todos los usuarios; la aplicación te lo pide para no llevarlo escrito dentro del programa.
setup-gog-client-link = Dónde encontrar el par de cliente de GOG Galaxy

## Epic

setup-epic-description = Conecta Epic mediante el flujo de su lanzador. Puedes desactivar este proveedor más tarde si cambia su API privada.
setup-epic-client-pair = Epic tampoco deja registrar aplicaciones, así que hace falta el par de cliente de su propio lanzador (Client ID y Client secret). No es una clave tuya y es el mismo para todos los usuarios; la aplicación te lo pide para no llevarlo escrito dentro del programa.
setup-epic-private-api = Epic no publica ninguna API de biblioteca: esto usa la API de su lanzador. Si un día deja de funcionar, puedes desactivar Epic y el resto de tu biblioteca seguirá igual.
setup-epic-client-link = Dónde encontrar el par de cliente del lanzador de Epic

## IGDB

setup-igdb-title = Añade fichas de juego más completas
setup-igdb-description = IGDB puede añadir portadas y resúmenes a tu colección local. La biblioteca funciona sin él.
setup-igdb-trust = Las credenciales de Twitch son tuyas y se quedan en este ordenador. IGDB es opcional y nunca bloquea la biblioteca.
setup-igdb-heading = Metadatos: IGDB
setup-igdb-client-secret = Client Secret
setup-igdb-intro = Necesitas una aplicación propia en el portal de Twitch. Es gratis para uso no comercial. Sin ella la biblioteca funciona igual, pero las fichas conservan el título de la tienda y no tienen portada.
setup-igdb-portal-asks = Cuando la registres, el portal te pedirá:
setup-igdb-redirect = OAuth Redirect URL: escribe http://localhost. Su formulario lo exige, pero esta aplicación nunca lo usa: pide el token con tus credenciales y sin redirección.
setup-igdb-client-type = Client Type: Confidential. Una aplicación pública no te da un Client Secret.
setup-igdb-name = Name: es único en todo Twitch, así que puede que tengas que probar más de uno.
setup-igdb-twitch-link = Registra tu aplicación en dev.twitch.tv

## IsThereAnyDeal (ITAD)

setup-itad-title = Da contexto de precios a tu lista de deseos
setup-itad-description = ITAD puede mostrar el mejor precio actual y el mínimo histórico de cada juego deseado.
setup-itad-trust = La clave de ITAD se queda en este ordenador. Los precios son opcionales, así que la lista de deseos sigue disponible sin ellos.
setup-itad-heading = Precios: IsThereAnyDeal
setup-itad-key-label = Clave de API de ITAD
setup-itad-country-label = País
setup-itad-intro = Pone precio a tu lista de deseos: lo que pide hoy cada tienda y el precio más bajo que ha tenido el juego. Sin esto la lista funciona igual, solo que sin precios.
setup-itad-register = Regístrate en ITAD, ve a tus aplicaciones y crea una: la clave aparece ahí y es gratis.
setup-itad-country-hint = Un código de dos letras. Decide qué tiendas usa la búsqueda y la moneda del precio.
setup-itad-link = Consigue tu clave en isthereanydeal.com

## The unlock screen: the encrypted store of secrets

setup-unlock-title = Desbloquea tu almacén local de secretos
setup-unlock-description = Escribe la frase de contraseña que protege las credenciales de este equipo.
setup-unlock-trust = La frase de contraseña descifra las credenciales locales. Nunca se envía a una tienda y la aplicación no guarda ninguna copia.
setup-unlock-heading = Frase de contraseña del almacén
setup-unlock-text = Este sistema no tiene un llavero donde guardar las claves, así que se cifran en un archivo. Si pierdes esta frase de contraseña, tendrás que escribir de nuevo las claves de API: la frase de contraseña no se guarda en ningún sitio.
setup-unlock-field = Frase de contraseña
setup-unlock-submit = Abre el almacén
setup-unlock-submitting = Abriendo…
