# Four ideas for the interface

These are proposals, not plans. No decision is made here, and no code changes.
Each page is a self-contained HTML file with mockups in the light and in the
dark mode: open it in a browser. The mockups use the colour tokens of
`app/src/ui/theme.rs` and invented games.

The patterns come from other applications, also from outside games. Only the
patterns are borrowed: no name, mark or look of those products is in a mockup.

| | [A · Keyboard first](a-keyboard-first.html) | [B · Shelves and diary](b-shelves-and-diary.html) | [C · The backlog as a board](c-backlog-board.html) | [D · Look before you buy](d-look-before-you-buy.html) |
| --- | --- | --- | --- | --- |
| The idea | One dense list that you drive from the keyboard, and a palette on `Ctrl K` that does everything. | A home of shelves of covers, the record as a page, and a diary of what you played. | One column for each status. To move a card changes the status. | The home is one question, "Do I have it?", answered from the stores, the family, Luna and the prices. Nothing on screen needs data that the user writes. |
| The patterns come from | Issue trackers, launchers and mail clients that are driven from the keyboard. | Media libraries and logging applications. | Planning boards and "Today – Upcoming – Someday" lists. | The answer box of a search engine, the "do you already have an account here" check of a password manager, price-comparison sites, streaming guides, the "nothing to do" home of a banking application. |
| Best for a user who | Manages hundreds of records and a long review queue. | Opens the application to browse and to remember. | Keeps the statuses up to date and plans what to play next. | Writes nothing, and opens the application to look before a purchase. |
| New data | None. The pinned views go in `preferences.json`. | The diary needs the two dates that `user_state` has and nothing writes. A dated "Abandoned" needs one new column. | None for the board. The user's own "Up next" order needs one new column and one use case; a derived order needs none. | None. One read-only use case asks ITAD for the price of a game that is not wished, and writes nothing. One switch in `preferences.json` for the automatic synchronisation. |
| Largest piece of work | Each command becomes a GPUI action, and each button sends that action. This touches every screen. | The shelves, the record page and the diary: about the size of plan `0005`. | The board with its moves, its keys and its undo. | The answer card and the pure rule behind it, which must be correct for each case of its failure table. About the size of plan `0005`. |
| Conventions that it touches | "One state for the two view modes", if a view becomes more than a source and its filters. | None, because the shelves do not read the filters and do not scroll sideways. | "One region that scrolls": five columns scroll, thus the document needs a written exception. | None is broken. It reopens two decisions of plan `0002`: the window opens at the library, and "Today" is a tab of its own. |
| The wrong choice when | The user opens the application a few times a week to look at the covers. | The user comes to manage the collection, or the dates of the diary must not be written. | Most games have no status: one column of 600 cards beside four that are almost empty. | The user keeps a backlog and wants the application to plan what to play: D keeps the status, but gives it no screen of its own. |

All four have the same limit: GPUI 0.2 has no accessibility tree, thus none
of them helps a user of a screen reader.

## What the owner said about A, B and C

The owner liked the three ideas and their colours, and found one problem in all
three: they depend on a user who keeps the data up to date. A needs statuses to
fill its views, B's diary and C's board need them more. He does not have that
discipline, and what he wants is to see what he has, to see what is on sale,
and not to buy a game that he already has in another store or that his Steam
family can lend. D answers that: every screen of D comes from data that the
application gets by itself, and the status, the rating and the notes stay as an
optional part of the record.

The ideas still combine. As before, the palette of A can go on top of B or of
C, and the "Up next" lane of C can be a shelf of B. With D, the palette of A can
be the question field, with
the same keys. The shelves of B can be the home of D under the field, if each
shelf is fed only by automatic data (lately played on Steam, owned two times,
lowest price now). The board of C does not combine with D, because it is the
status itself.
