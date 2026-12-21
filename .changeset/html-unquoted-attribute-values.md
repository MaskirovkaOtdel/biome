---
"@biomejs/biome": patch
---

Fixed unquoted HTML attribute values losing their first and last characters when read as static values. `<script type=module>` is now recognised as a module script, and values such as `lang=ts` keep all of their characters.
