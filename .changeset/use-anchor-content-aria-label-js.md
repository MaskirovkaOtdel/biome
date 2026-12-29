---
"@biomejs/biome": patch
---

Fixed [#11913](https://github.com/biomejs/biome/issues/11913): a false positive in [`useAnchorContent`](https://biomejs.dev/linter/rules/use-anchor-content/) for JavaScript and JSX files. The rule no longer reports an anchor whose only accessible name is a non-empty `aria-label`, so `<a aria-label="Navigate to home"></a>` is now valid. This brings the JavaScript rule to parity with the HTML rule, which was fixed earlier.
