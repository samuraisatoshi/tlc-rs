use tla_metal::{available, VisitedTable};

#[test]
fn the_visited_table_inserts_once_and_rejects_duplicates() {
    if !available() {
        return;
    }
    let mut table = VisitedTable::new(1 << 12).expect("table");
    let mut flags = Vec::new();
    table
        .insert_batch(&[1u64, 2, 3, 2, 1], &mut flags)
        .expect("insert");
    assert_eq!(flags, vec![true, true, true, false, false]);
    assert_eq!(table.len(), 3);
    table.insert_batch(&[3u64, 4], &mut flags).expect("again");
    assert_eq!(flags, vec![false, true]);
    assert_eq!(table.len(), 4);
}
