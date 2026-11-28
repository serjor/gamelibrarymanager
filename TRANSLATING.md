# Translating Game Library Manager

The interface is in English and in Spanish of Spain (`es-ES`). You can add a
language, or correct one, with no Rust: each language is a folder of
[Fluent](https://projectfluent.org/) files. The page of the project is in the
same two languages: see [The page of the project](#the-page-of-the-project).

```
app/i18n/
  en/        the source: each message that the code shows
    common.ftl  ask.ftl  library.ftl  wishlist.ftl  review.ftl  setup.ftl  shell.ftl
  es-ES/     Spanish of Spain, complete
    …the same files
```

- **English is the source.** The code names each message by its identifier,
  and `en` gives the text. Do not change the identifiers.
- **A message that a language does not have is shown in English.** A part
  translation is never an empty label, so you can commit a translation that is
  not complete.
- **A new folder is a new language.** The build puts each folder of `app/i18n/`
  inside the binary, and the selector in Utilities shows it by the name that its
  `language-name` gives. No change to the code is necessary.
- **The folder name is a language tag**: `fr`, `pt-BR`, `de`. Use a region only
  when the language differs between regions.

## The page of the project

The page on GitHub Pages is [`site/index.html`](site/index.html), in English.
Each translation is a page beside it: `site/index.es.html`. Translate the
text, and keep the markup as it is:

- The room reads what each thing says from the list "The room, in words":
  keep each `data-id`, `data-kind`, `data-verb`, `data-name` and `data-text`.
  The words of a verb are the text of its button, and its `data-verb` is its
  key: translate the text, not the key.
- The downloads find the file of the latest release by `data-asset`. Do not
  write a number of a version in the text: the page reads it from GitHub.
- Add your language to the list `<ul class="langs">` of **each** page, with
  its own name: `<li><a href="index.fr.html" hreflang="fr" lang="fr">Français</a></li>`.
  Add a `<link rel="alternate" hreflang="fr">` in the `<head>` of each page too.

`cargo test -p gamelibrarymanager --test site` examines the pages: a
translation must keep the markup of the English page, and each page must
offer each language.

## The rules of a message

- Keep each `{ $variable }` of the English message. You can move it, and you
  can leave out one that your language does not need (for example a `$count`
  that only selects the plural).
- Use the plural forms of your language. Fluent selects them from the CLDR
  rules:

  ```ftl
  common-games =
      { $count ->
          [one] { $count } juego
         *[other] { $count } juegos
      }
  ```

- `common.ftl` says how your language writes a number and a price:
  `number-decimal-separator`, `number-group-separator`, `number-group-minimum`,
  `money-with-symbol` and `money-with-code`. The comments in `en/common.ftl`
  explain each one.
- The names of the stores and of the services (Steam, GOG, Epic, IGDB,
  IsThereAnyDeal, Luna) are names: do not translate them.
- The dates stay in the form `2026-08-15 14:30`, in UTC, in each language.

`cargo test -p gamelibrarymanager --lib i18n` examines the catalogues: each file
must parse, each message must exist in English, and a translation must use only
the variables of the English message. CI runs it on each pull request.

## Translation platforms

Both platforms are free for an open-source project, and both read and write
Fluent. They commit to the repository, so the folder layout above is all that
they need.

### Weblate (Hosted Weblate, the "Libre" plan)

1. Ask for the [Libre plan](https://hosted.weblate.org/hosting/) for
   `serjor/gamelibrarymanager`.
2. Make one component for each file of `app/i18n/en/`, or one component and
   the "Component discovery" add-on with this regular expression:
   `app/i18n/(?P<language>[^/]*)/(?P<component>[^/]*)\.ftl`
3. The settings of each component:

   | Setting | Value |
   | --- | --- |
   | File format | Fluent file |
   | File mask | `app/i18n/*/ask.ftl` (the name of the component) |
   | Monolingual base language file | `app/i18n/en/ask.ftl` |
   | Template for new translations | `app/i18n/en/ask.ftl` |
   | Language code style | BCP style using hyphen as a separator |
   | Source language | English |

4. For the page, make one more component:

   | Setting | Value |
   | --- | --- |
   | File format | HTML file |
   | File mask | `site/index.*.html` |
   | Monolingual base language file | `site/index.html` |
   | Template for new translations | `site/index.html` |

5. Give the Weblate push user access to the repository, or let Weblate open
   pull requests.

### Crowdin (the "Open Source" license)

1. Ask for the [open-source license](https://crowdin.com/page/open-source-project-setup-request).
2. Connect the repository with the GitHub integration. It reads
   [`crowdin.yml`](crowdin.yml) at the root, which already names the source
   files of the application and of the page, and where each translation goes.

## Glossary for Spanish of Spain

The Spanish of the interface uses *tú*, the vocabulary of Spain (*ordenador*,
not *computadora*), and short sentences, as the English does.

| English | Español (España) |
| --- | --- |
| Do I have it? | ¿Lo tengo? |
| On sale | En oferta |
| What I have | Lo que tengo |
| Utilities | Utilidades |
| library | biblioteca |
| record (of a game) | ficha |
| copy (of a game in a store) | copia |
| store | tienda |
| wishlist | lista de deseos |
| wish | deseo |
| review queue / Review | cola de revisión / Revisión |
| to match / matching | emparejar / emparejamiento |
| to synchronise | sincronizar |
| sign in | iniciar sesión |
| to disconnect | desconectar |
| to export | exportar |
| skin | aspecto |
| theme (Light, Dark, System) | tema (Claro, Oscuro, Sistema) |
| status (Backlog, Playing, Finished, Abandoned) | estado (Pendiente, Jugando, Terminado, Abandonado) |
| rating | valoración |
| notes | notas |
| played / time played | jugado / tiempo jugado |
| time to beat | duración |
| main story · extras · all | historia · extras · completo |
| price / lowest price / historical low | precio / precio más bajo / mínimo histórico |
| full price | precio completo |
| discount | descuento |
| Steam Family | Familia de Steam |
| to lend | prestar |
| On Luna | En Luna |
| catalogue | catálogo |
| check (the verdict) | compruébalo |
| switched off | desactivado |
| key (API key) | clave |
| credential | credencial |
| keyring | llavero |
| device / console | dispositivo / consola |
| cover | portada |
| genre | género |
