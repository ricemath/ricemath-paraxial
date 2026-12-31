# Language coverage

Each language package gives you the same functions as the C header. A function that a language does not
have is in this page with the reason, or in the list `tools/language_gaps.txt`, which the checker
`tools/check_language_functions.py` reads. The list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel-xll | version | the add-in lists worksheet functions that calculate; the version of the library is the version of the add-in file |
