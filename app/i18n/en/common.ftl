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
