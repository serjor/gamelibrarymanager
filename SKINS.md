# Write a skin

A skin changes how Game Library Manager looks: the colours, the fonts and the
corners. It does not change the layout, the texts or what a screen shows.

A skin is one JSON file. You put it in the skins folder, you click **Reload
skins** in Utilities, and you select it in **Skin**.

A skin is not code and it is not a stylesheet. It gives values to a closed list
of names, and the application examines each value before it applies the skin.

## The skins folder

The application makes the folder when it starts. **Open skins folder** in
Utilities opens it. Its place is in the data directory of the application:

| System | Folder |
| --- | --- |
| Linux | `~/.local/share/com.serjor.gamelibrarymanager/skins` |
| macOS | `~/Library/Application Support/com.serjor.gamelibrarymanager/skins` |
| Windows | `%APPDATA%\com.serjor.gamelibrarymanager\skins` |

The application reads only:

- The files that end in `.json`, in the folder itself. It does not read
  subfolders.
- Files of 64 KB or less, in UTF-8.
- The real file. A link is refused.
- The first 50 files, in the order of their names.

## A complete example

```json
{
  "format": 2,
  "id": "neon-night",
  "name": "Neon Night",
  "author": "Ana",
  "fonts": { "display": "Press Start 2P", "mono": "JetBrains Mono" },
  "radius": { "s": 0, "m": 0, "l": 2 },
  "light": {
    "background": "#f4f1ff",
    "surface": "#ffffff",
    "text": "#1a1033",
    "text-muted": "#4d3f73",
    "accent": "#5a1cc8",
    "scrim": "#1a103394"
  },
  "dark": {
    "background": "#0b0618",
    "surface": "#140c2a",
    "text": "#efe8ff",
    "text-muted": "#b9acd9",
    "accent": "#b48cff",
    "scrim": "#000000ad"
  }
}
```

## The fields

| Field | Rule |
| --- | --- |
| `format` | Necessary. It is `2`. |
| `id` | Necessary. 1 to 40 characters: `a`–`z`, `0`–`9` and `-`. Two files with the same `id` are both refused. The `id` of an included skin is refused. |
| `name` | Necessary. One line, up to 60 characters. The selector shows it. |
| `author` | Optional. One line, up to 60 characters. The selector shows it after the name. |
| `fonts` | Optional. `body`, `display` (titles) and `mono` (figures). See [The fonts](#the-fonts). |
| `radius` | Optional. `s`, `m` and `l`. See [The corners](#the-corners). |
| `light`, `dark` | Necessary, both of them. The colours of each mode. An empty object `{}` is permitted. |

A value that you do not give keeps the value of the Default skin, in that mode.
Give all of the colours if your background is far from the Default background:
a Default colour was not made for your background.

The application ignores a field, a font slot, a corner or a colour name that it
does not know, and it shows a warning. A skin for a later version of the
application thus still works, with no new parts.

## The colours

The keys of `light` and `dark` are the names of this table. A colour is the
text `"#rrggbb"`, or `"#rrggbbaa"` for a colour with alpha. Nothing else: no
`#rgb`, no `rgb()`, no names such as `red`.

| Names | What they colour |
| --- | --- |
| `background` | The page. It must be opaque. |
| `surface`, `surface-raised`, `surface-sunken` | Panels, raised panels such as menus, sunken areas. |
| `surface-accent`, `surface-selected` | A hovered row, a selected row. |
| `surface-backlog`, `surface-error` | The background of a backlog mark and of an error. |
| `placeholder` | A cover that has no image. |
| `border`, `border-strong` | Lines, and the lines of controls. |
| `text`, `text-muted` | Text and secondary text. |
| `accent`, `accent-hover`, `on-accent` | Links and the primary button; `on-accent` is the text on the button. |
| `command-accent`, `command-accent-hover` | The commands of the management screens. |
| `archive-accent`, `archive-accent-strong`, `archive-surface` | The collection screens: the wall of covers and the game record. |
| `focus` | The ring of the keyboard focus. |
| `error` | Error text. |
| `scrim` | What covers the screen behind a sheet. Give it alpha. |
| `icon-frame`, `icon-card-a`, `icon-card-b`, `icon-card-c` | The mark of the application. |
| `art-pattern-a`, `art-pattern-b`, `art-pattern-c`, `art-pattern-d` | The patterns of a cover with no image. |
| `status-backlog`, `status-playing`, `status-finished`, `status-abandoned` | The status of a game. |
| `price-low` | A price at its historical low. |

## The fonts

A skin names a font family. It cannot bring a font file: the application loads
no font from a folder, from the system or from the network. Each value of
`fonts` is `"default"` (the font of the Default skin) or the exact name of one
of these families, which the application includes:

IBM Plex Sans, Press Start 2P, VT323, DotGothic16, Anton, Archivo Narrow,
Rajdhani, JetBrains Mono, IBM Plex Mono, Saira, Silkscreen, Cinzel,
EB Garamond and Pixelify Sans.

IBM Plex Sans is the font of the Default skin. A slot that you do not give
uses it.

The interface writes text in three weights: regular, semibold and bold. IBM
Plex Sans has the three. The other families have fewer, and a weight that a
family does not have uses the nearest one that it has:

- Press Start 2P, VT323, DotGothic16 and Anton have one weight. All of their
  text has that weight.
- Rajdhani has semibold and bold. Its regular text is semibold.
- The other families have regular and bold. Their semibold text is bold.

Keep `body` legible. A pixel font is good for `display`, the titles. In the
table of the library it is hard to read.

## The corners

`radius` gives the three corners of the interface. Each value is a number of
pixels from `0` to `24`, with no unit and no quotation marks: `4`, not `"4px"`.

| Name | Where |
| --- | --- |
| `s` | Small parts: marks and chips. |
| `m` | Controls: buttons and fields. |
| `l` | Panels and sheets. |

## The contrast

The application measures the contrast in each mode, with your values and the
Default values that you do not change. If a pair is below its minimum, the skin
is refused, and Utilities shows the pair and the ratio:

| Text | On | Minimum |
| --- | --- | --- |
| `text`, `text-muted` | `background` and `surface` | 4.5:1 |
| `status-backlog`, `status-playing`, `status-finished`, `status-abandoned` | `background` and `surface` | 4.5:1 |
| `accent` | `background` and `surface` | 4.5:1 |
| `accent-hover` | `surface` | 4.5:1 |
| `archive-accent-strong` | `background` | 4.5:1 |
| `on-accent` | `accent`, `command-accent` and `command-accent-hover` | 4.5:1 |
| `error` | `surface-error` | 4.5:1 |
| `price-low` | `surface` | 4.5:1 |
| `archive-accent-strong`, `text` | `archive-surface` | 4.5:1 |
| `text` | `surface-accent`, `surface-backlog` and `surface-sunken` | 4.5:1 |
| `focus` | `background` | 3:1 |

4.5:1 is the WCAG AA minimum for usual text. A colour with alpha is measured
as the interface draws it: on the surface that is behind it.

## When a skin is not applied

Utilities lists each file that it does not apply, with the reason. These are
the reasons:

| Reason | What to do |
| --- | --- |
| The file is not JSON, or it is not a JSON object. | Correct the syntax. A comma after the last value is not JSON. |
| `format` is not `2`. | See [A skin of format 1](#a-skin-of-format-1). |
| `id`, `name` or `author` does not obey its rule. | See [The fields](#the-fields). |
| `light` or `dark` is not there. | Give the two modes. |
| A colour is not `#rrggbb` or `#rrggbbaa`. The reason names the mode and the colour. | Write the colour in one of the two forms. |
| A font is not a family of the list. | Use the exact name, or `"default"`. |
| A corner is not a number from 0 to 24. | Write a number with no unit. |
| A pair has too little contrast. The reason gives the mode, the pair and the ratio. | Change one of the two colours. |
| Two files have the same `id`, or the `id` is that of an included skin. | Give each skin an `id` of its own. |
| The file is a link, is not UTF-8, or has more than 64 KB. | Put a real, small text file in the folder. |

The application refuses a skin so that it cannot make the interface hard to
read or hard to use. It does not correct a value and it does not apply a part
of a skin.

If the skin that you selected leaves the folder or stops being valid, the
application applies Default and keeps your choice. When the file comes back,
click **Reload skins**.

## A skin of format 1

Format 1 was the format of the versions that drew the interface with a
stylesheet. The application does not read it now. To write a skin of format 1
again:

1. Change `"format": 1` to `"format": 2`.
2. Write each colour as `#rrggbb` or `#rrggbbaa`. `#abc` becomes `#aabbcc`.
   `rgba(17, 17, 17, 0.58)` becomes `#11111194`: the alpha is the last two
   digits, from `00` to `ff`.
3. Remove `shadow-soft` and `shadow-raised` from `light` and `dark`.
4. Replace `shared` with `radius`: `"radius-m": "6px"` becomes
   `"radius": { "m": 6 }`. Remove the other values of `shared`. A skin cannot
   change the text sizes, the line heights, the spaces or the motion now.
5. In `fonts`, change `"system"` to `"default"`.
6. Remove `$schema`. Format 2 has no schema file. If you keep the field, the
   application ignores it and gives no warning.

## Examples

The ten included skins are in [`app/assets/skins/`](app/assets/skins/). They
use the same format, and the application examines them as it examines yours.
