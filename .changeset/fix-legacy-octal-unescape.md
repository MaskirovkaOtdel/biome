---
"@biomejs/biome": patch
---

Fixed a crash when decoding JavaScript strings that contain legacy octal escape sequences such as `\07` or `\77`. Biome now decodes these escapes instead of panicking.
