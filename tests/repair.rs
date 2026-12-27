use ternary_spreadsheet::*;

#[test]
fn odd_references_are_errors_not_panics() {
    for s in ["é1", "1é", "ABé12", "AAAAAAAAAAAAAAAA1", "A0", ""] {
        assert_eq!(Grid::parse_cell_ref(s), None, "{s:?}");
    }
    let mut e = FormulaEngine::new(Grid::new(3, 3));
    assert!(e.evaluate("=SUM(é1)").is_err());
    assert!(e.evaluate("=SUM(é1:é2)").is_err());
}

#[test]
fn absurd_work_is_refused_or_clipped() {
    let g = Grid::new(usize::MAX, 0);
    assert_eq!(g.dimensions(), (0, 0));
    let mut e = FormulaEngine::new(Grid::new(3, 3));
    assert!(e.evaluate("=EVOLVE(A1:C3, 4000000000)").is_err());
    let n = e.evaluate("=EVOLVE(A1:ZZZZ999999999999, 2)");
    assert!(n.is_ok(), "{n:?}");
    let mut g = Grid::new(2, 2);
    let cfg = MutationConfig::default();
    autofill_mutate(&mut g, 0, 0, 0, 0, usize::MAX, usize::MAX, &cfg);
    assert_eq!(
        fitness_heatmap_range(&g, 0, 0, usize::MAX, usize::MAX).len(),
        2
    );
}

#[test]
fn nan_fitness_sorts_last() {
    let fits = [0.0, f64::NAN, 2.0, -1.0, f64::NAN, 3.0, 1.0];
    let want = [3.0, 2.0, 1.0, 0.0, -1.0];
    let n = fits.len();
    for axis in [SortAxis::Row, SortAxis::Column] {
        let mut g = if axis == SortAxis::Row {
            Grid::new(n, 1)
        } else {
            Grid::new(1, n)
        };
        for (i, f) in fits.iter().enumerate() {
            let (r, c) = if axis == SortAxis::Row {
                (i, 0)
            } else {
                (0, i)
            };
            g.get_mut(r, c).unwrap().set_fitness(*f);
        }
        sort_by_fitness(&mut g, axis);
        let got: Vec<f64> = g.cells().iter().map(|c| c.fitness).collect();
        assert_eq!(got[..want.len()], want);
    }
}
