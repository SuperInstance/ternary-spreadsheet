# Changelog

## 0.2.0

Also the first release with the fixes already on the default branch (EXHAUSTIVE side effects, autofill counting).

- A cell reference with non-ASCII or very long column names is an error, not a panic.
- `EVOLVE` refuses more than 1,000,000 cell updates.
- Grids over 2^20 cells are empty; ranges are clipped to the grid (`fitness_heatmap_range` no longer pads outside it).
- Rows and columns with NaN fitness sort last.
