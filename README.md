<h1 align="center">High Logic Font Creator - Glyph Editor and Font Export Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>High Logic Font Creator - glyph editor, vector outlines, font export, type design</i></p>

<p align="center"><img src="./assets/cover.png" alt="High Logic Font Creator on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Click to Install</h2>

<p align="center">
  <a href="https://bozkurtibrahim.github.io/high-logic-font-creator/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About High Logic Font Creator

High Logic Font Creator is a Windows type design application from High Logic for drawing and editing glyphs with vector outlines, then exporting finished typefaces as font files. It is aimed at type designers and letterers who want direct control over contours and metrics.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 10 capable | DirectX 11 capable |
| Storage | 500 MB free space | 1 GB free space (SSD) |
| Glyph source | Blank new font | Existing OTF/TTF to edit |

## Recipes

### Recipe 1: Draw a glyph from a blank contour

Start a new capital letter by placing anchor points and closing the outline.

1. Open File > New Font and pick a units-per-em value.
2. Double-click the glyph cell for "A" in the Glyph Overview grid.
3. Select the Contour tool and click to place points, dragging to pull curve handles.
4. Click the first point again to close the contour.

**Gotcha:** Open contours do not fill or export; check the status bar for an unclosed path warning before moving on.

### Recipe 2: Import an SVG outline into a glyph

Reuse vector artwork by bringing an SVG into a single glyph cell.

1. Open the target glyph in the Glyph Edit window.
2. Choose File > Import and set the file type to SVG.
3. Align the artwork to the baseline and sidebearings using the transform dialog.
4. Use Edit > Correct Contours to fix direction and overlaps.

**Gotcha:** Imported SVG paths often arrive with the wrong winding direction, so run contour correction before any fill preview.

### Recipe 3: Adjust kerning between two letters

Fix spacing between a problem pair without touching the whole font.

1. Open the Kerning window from the Tools menu.
2. Select the first and second glyph from the pair list.
3. Drag the preview letters until the gap matches nearby pairs.
4. Enter the value and click Apply to store the pair.

**Gotcha:** Kerning values in font units scale with units-per-em, so recheck pairs if you change that setting later.

### Recipe 4: Generate accented glyphs automatically

Build A-acute, A-grave and similar composites from existing base letters.

1. Open Tools > Glyph Transformer or the composites wizard.
2. Select the base glyph and mark components.
3. Pick the target accented characters and confirm placement of the marks.
4. Review each generated glyph and nudge accents where needed.

**Gotcha:** Auto-placed accents can collide with tall base letters, so inspect capitals with diagonal strokes.

### Recipe 5: Export the font as OTF and TTF

Produce installable font files from the working source.

1. Run File > Export Font and choose OpenType or TrueType.
2. Set naming fields, style and weight in the export dialog.
3. Pick an output folder and confirm the glyph range.
4. Install the exported file to test it in another app.

**Gotcha:** Missing required name table entries cause install failures, so fill every naming field before export.
​
### Recipe 6: Batch-edit sidebearings across a range

Set consistent left and right spacing for a whole group of glyphs.
​
1. Select a range of glyphs in the Glyph Overview grid.
2. Open Tools > Metrics or the sidebearing editor.
3. Enter left and right values, or scale existing ones by a percentage.
4. Apply, then compare a test string in the preview panel.

**Gotcha:** Scaling sidebearings affects every selected glyph, including narrow punctuation, so exclude marks from the batch first.

## FAQ

### Can High Logic Font Creator open existing OTF and TTF files for editing?

Yes. Open a font file through File > Open, and the glyphs load into the Glyph Overview grid as editable outlines with their metrics intact.

### Does it support color fonts or variable font axes?
​
Standard outline fonts are the core workflow. Check the export dialog for the formats your installed version offers before committing to a variable or color design.

### How do I test a font before exporting it?

Use the built-in preview panel to render sample text at different sizes, or export a test build and install it to check rendering in other applications.

### What file formats can I import for individual glyphs?

SVG is the usual route for vector artwork. Raster images can be imported as a background layer for tracing, then redrawn with the Contour tool.

## Notes

High Logic Font Creator is a product of High Logic. Windows is a trademark of Microsoft Corporation. Feature names, menus and export options may differ between releases, so confirm behavior against the documentation shipped with your version.

<!-- m:73bfad4007 -->
