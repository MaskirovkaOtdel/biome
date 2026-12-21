---
"@biomejs/biome": patch
---

Fixed incorrect resolution of nested CSS selectors that start with a combinator. A rule such as `> li` nested inside `.menu > ul` was resolved as the descendant selector `.menu > ul li`; it is now resolved with the combinator from the source, as `.menu > ul > li`. This affects the CSS semantic model used by rules such as `noDuplicateSelectors` and `noDescendingSpecificity`.
