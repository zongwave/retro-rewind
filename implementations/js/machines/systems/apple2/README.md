# Apple II (JS machine layer)

- `hgr.js` — Hi-Res page renderer (artifact colors + mono). Extracted from the
  verified sabotage web renderer; consumes 8192-byte linear HGR pages
  (hiresIndex order). Consumed by swashbuckler workshop tools; sabotage keeps
  its in-tree copy until it is refactored to import this one.
