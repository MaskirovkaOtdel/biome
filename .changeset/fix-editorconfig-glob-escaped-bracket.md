---
"@biomejs/biome": patch
---

Fixed editorconfig globs so that an escaped closing bracket inside a bracket expression is treated as a literal `]` character. Previously, a pattern such as `[\]ab].g` never matched `].g`, and the corresponding `.editorconfig` sections and overrides were silently not applied.
