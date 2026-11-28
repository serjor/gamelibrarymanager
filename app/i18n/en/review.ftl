# The text of the area "review" of the interface. English is the source.
# See TRANSLATING.md at the root of the repository.

## The head of the screen

# The title of the screen. $count is the number of copies in the queue.
review-title = To review ({ $count })
# Under the title. $count is the number of copies in the queue.
review-summary =
    { $count ->
        [one] { $count } copy is not joined to a game. They count as yours in every answer until you check them.
       *[other] { $count } copies are not joined to a game. They count as yours in every answer until you check them.
    }
# The two buttons that select how the queue shows.
review-mode-one = One at a time
review-mode-all = All
# $url is the address that the application refused to open.
review-link-refused = Could not open { $url }: it is not a page that the application opens

## The empty queue

review-empty-title = Review queue is clear
# "Match" is the name of a button of the application.
review-empty-text = There is nothing to review. Synchronise a store or run Match when you have new records.

## "One at a time": one question about one copy

review-one-heading = Is this the same game?
# At the right of the heading: "3 of 12".
review-one-position = { $position } of { $total }
# Above the title of the copy. $store is the name of the store.
review-one-store-kicker = Your { $store } library
# Under the title of the copy. $store is the name of the store.
review-one-store-detail = Copy on { $store }
# Above the name of the best IGDB record. $count is the number of candidates.
review-one-igdb-kicker = IGDB · best of { $count }
# Under the name of the best IGDB record, when IGDB gives no year.
review-one-year-unknown = year unknown
# After the year of the best record. $name is the name of the second record.
review-one-other-candidate = the other candidate is { $name }
# After the year of the best record. $name and $year are the name and the
# year of the second record.
review-one-other-candidate-year = the other candidate is { $name } ({ $year })
# In place of the name of the best record, when IGDB has no candidate.
review-one-igdb-unknown = IGDB does not know this game
review-one-neither-detail = "Neither" makes a record with the title of the store.
# The four answers.
review-one-yes = Yes, the same
review-one-other = It is the other one
review-one-neither = Neither
review-one-later = Later — it still counts as yours
# Under the answers. It names the buttons "Neither" and "Later".
review-one-explanation = The two first buttons write a link, as the review does now. "Neither" makes a record with the title of the store. "Later" writes nothing.

## "One at a time": every copy was put for later

review-all-later-title = Every copy is for later
review-all-later-text = They count as yours in every answer until you check them. They come back when you open Review again.
review-start-again = Start again

## "All": the table of the queue

# The title of the group of copies whose best candidates have the same
# score. $count is the number of copies in the group.
review-group-ties-title = Equal scores ({ $count })
review-group-ties-guidance = The best candidates have the same score. Almost always they are the same record repeated in IGDB or editions of the same game, but not always: two different games can have the same name, and thus the application does not decide alone. The cover and the year tell them apart.
# The title of the other copies. $count is the number of copies in the group.
review-group-singles-title = The remainder ({ $count })
# "will match with" is the name of a column of the table.
review-group-singles-guidance = Here one candidate wins clearly, thus it comes already selected. Examine the "will match with" column and change what is not correct: nothing is written until you confirm.
# The names of the columns. The table shows them in capital letters.
review-column-in-the-store = In the store
review-column-store = Store
review-column-will-match-with = Will match with
review-column-year = Year
review-column-similarity = Similarity
review-column-other-records = Other IGDB records
# In the column "Will match with", when no record is selected.
review-not-chosen = not chosen
# In the column of the other records, when IGDB has no candidate.
review-no-candidates = IGDB does not know this game.
review-without-metadata = None: make a record with the title of the store

## "All": the bar of the batch

# The button that writes the batch. $count is the number of matches.
review-confirm =
    { $count ->
        [one] Confirm { $count } match
       *[other] Confirm { $count } matches
    }
review-confirming = Confirming…
review-clear-selection = clear selection
