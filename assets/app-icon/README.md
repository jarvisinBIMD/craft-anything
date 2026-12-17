# Orochi Labs app icon

A lab flask with a green snake on a deep purple rounded tile (`#2b1650`, snake `#8fe36a`).
Original artwork, MIT OR Apache-2.0 (see `LICENSE.txt`).

- `craft-anything.svg`: the master SVG (also the hicolor scalable icon). File names keep the
  upstream `craft-anything` stem so the build and packaging scripts keep working.
- `craft-anything-1024.png`, `craft-anything.ico`, `craft-anything.icns`, `hicolor/<size>/apps/`:
  renders of that SVG (made with PIL from the same geometry; `packaging/icons.sh` can remake them
  from the SVG with its own tools).
