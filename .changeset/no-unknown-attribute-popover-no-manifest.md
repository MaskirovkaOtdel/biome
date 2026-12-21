---
"@biomejs/biome": patch
---

Fixed [#12718](https://github.com/biomejs/biome/issues/12718): the `noUnknownAttribute` rule no longer reports React 19 properties such as `popoverTarget` and `popoverTargetAction` as unknown when no `package.json` can be found. The rule now assumes React 19 or later in that case.
