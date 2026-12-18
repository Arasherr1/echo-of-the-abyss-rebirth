# Court typography

`CourtSans.ttf` and `CourtSerif.ttf` are Latin-focused subsets of
DejaVu Sans and DejaVu Serif 2.37, respectively (see LICENSE.txt).
The face names remain DejaVu; the filenames describe their in-game role.
Both are embedded in the binary, with the original license shipped alongside
desktop packages. No external font service or Python is needed to play.

To regenerate from the corresponding upstream font files using fonttools:

```sh
pyftsubset DejaVuSans.ttf --unicodes='U+0020-007E,U+00A0-00FF,U+2000-206F,U+2190-2199,U+25A0-25CF' --layout-features='*' --output-file=CourtSans.ttf
pyftsubset DejaVuSerif.ttf --unicodes='U+0020-007E,U+00A0-00FF,U+2000-206F,U+2190-2199,U+25A0-25CF' --layout-features='*' --output-file=CourtSerif.ttf
```

These subsets cover the current English labels, including em dashes and
the middle dot. They do not constitute Persian/RTL localization support.
