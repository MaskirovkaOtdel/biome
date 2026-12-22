---
"@biomejs/biome": patch
---

Fixed [#13106](https://github.com/biomejs/biome/issues/13106): applying safe and unsafe fixes no longer hangs when the fixes of two rules undo each other, as with [`useAriaActivedescendantWithTabindex`](https://biomejs.dev/linter/rules/use-aria-activedescendant-with-tabindex/) and [`noNoninteractiveTabindex`](https://biomejs.dev/linter/rules/no-noninteractive-tabindex/). Biome now stops applying fixes and reports the conflicting rules instead.
