use super::*;

fn node(target: TreeTarget, title: &str, children: Vec<Arc<Node>>) -> Arc<Node> {
    let mut node = Node::new(target, title);
    node.children = children;
    Arc::new(node)
}

fn study(id: &str, children: Vec<Arc<Node>>) -> Arc<Node> {
    node(TreeTarget::Study(id.into()), id, children)
}

fn diamond(layers: usize) -> (Vec<Arc<Node>>, TreeTarget) {
    let target = TreeTarget::Document("lab/project/repo/claims/C-0013.md".into());
    let mut children = vec![node(target.clone(), "Measured latency", vec![])];
    for level in 0..layers {
        children = vec![
            study(&format!("first-{level}"), children.clone()),
            study(&format!("second-{level}"), children),
        ];
    }
    (children, target)
}

#[test]
fn filtered_diamond_keeps_every_path_without_enumerating_rows() {
    let (roots, target) = diamond(25);
    let view = View {
        filter: "c-0013".into(),
        ..View::default()
    };
    let rows = VisibleRows::new(&roots, Lang(false), &view);
    assert_eq!(rows.len(), 100_663_294);
    assert_eq!(rows.entries.len(), 51);

    let first = locate(&roots, &target, None).unwrap();
    assert_eq!(rows.rank(&first), Some(25));
    assert_eq!(rows.get(25).unwrap().key, first);
    let final_row = rows.get(rows.len() - 1).unwrap();
    assert_eq!(final_row.node.target, target);
    assert_eq!(rows.rank(&final_row.key), Some(rows.len() - 1));
    assert_eq!(
        locate(&roots, &target, Some(&final_row.key)),
        Some(final_row.key)
    );
    assert!(rows.get(rows.len()).is_none());
    assert_eq!(
        rows.find(rows.len(), true, |node| starts_with(
            node,
            Lang(false),
            "c-00"
        )),
        Some(25)
    );
    assert_eq!(
        rows.find(rows.len() - 5, false, |node| node.target == target),
        Some(rows.len() - 3)
    );
    assert_eq!(rows.find(0, true, |node| node.title == "Absent"), None);
}

#[test]
fn explicit_collapse_and_reveal_distinguish_paths_to_the_same_document() {
    let (roots, target) = diamond(1);
    let mut view = View {
        filter: "measured c-0013".into(),
        ..View::default()
    };
    let first = locate(&roots, &target, None).unwrap();
    let second = RowKey(vec![roots[1].target.clone(), target.clone()]);
    let first_group = RowKey(vec![roots[0].target.clone()]);
    assert_eq!(locate(&roots, &target, Some(&second)), Some(second.clone()));
    assert!(passes_filter(&roots, &second, Lang(false), &view.filter));
    assert!(!passes_filter(&roots, &second, Lang(false), "c-0014"));

    let before_toggle = view.clone();
    view.set_open(first_group, false);
    let rows = VisibleRows::new(&roots, Lang(false), &view);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.rank(&first), None);
    assert_eq!(rows.rank(&second), Some(2));
    assert!(!rows.get(0).unwrap().open);
    assert!(rows.get(1).unwrap().open);
    let restored = VisibleRows::new(&roots, Lang(false), &before_toggle);
    assert_eq!(restored.rank(&first), Some(1));
    assert_eq!(restored.rank(&second), Some(3));
}

#[test]
fn files_window_can_read_rows_far_down_without_flattening_all_rows() {
    const WINDOW: usize = 32;
    let start = std::time::Instant::now();
    let files = (0..10_000)
        .map(|id| {
            let name = format!("file-{id:05}.md");
            node(
                TreeTarget::File("project".into(), "repo".into(), name.clone()),
                &name,
                vec![],
            )
        })
        .collect();
    let binding = node(
        TreeTarget::Binding("project".into(), "repo".into(), ".".into()),
        "Folder",
        files,
    );
    let roots = vec![study("project", vec![binding])];
    let rows = VisibleRows::new(&roots, Lang(false), &View::default());
    let build_time = start.elapsed();
    assert_eq!(rows.len(), 10_002);
    assert_eq!(rows.entries.len(), 10_002);

    let last_start = (rows.len() - 1) / WINDOW * WINDOW;
    let last_window: Vec<_> = (last_start..rows.len())
        .map(|index| rows.get(index).unwrap())
        .collect();
    assert_eq!(last_window.len(), 18);
    assert_eq!(last_window.last().unwrap().node.title, "file-09999.md");
    assert_eq!(
        rows.rank(&last_window.last().unwrap().key),
        Some(rows.len() - 1)
    );
    assert_eq!(
        rows.find(last_start, false, |node| starts_with(
            node,
            Lang(false),
            "file-09999"
        )),
        Some(rows.len() - 1)
    );
    println!("Workbench Files: indexed {} rows in {build_time:?}. Materialized {} rows of the last window of {WINDOW}.", rows.len(), last_window.len());
}

#[test]
fn counts_saturate_without_overflow_at_the_addressable_rank_limit() {
    let (roots, target) = diamond(usize::BITS as usize + 1);
    let view = View {
        filter: "c-0013".into(),
        ..View::default()
    };
    let rows = VisibleRows::new(&roots, Lang(false), &view);
    assert_eq!(rows.len(), usize::MAX);
    let last = rows.get(usize::MAX - 1).unwrap();
    assert_eq!(rows.rank(&last.key), Some(usize::MAX - 1));
    assert_eq!(
        rows.find(usize::MAX, true, |node| node.target == target),
        Some(usize::BITS as usize + 1)
    );
}

fn two_projects() -> (Vec<Arc<Node>>, RowKey, RowKey) {
    let first = TreeTarget::Document("lab/one/repo/claims/C-0001.md".into());
    let second = TreeTarget::Document("lab/two/repo/claims/C-0002.md".into());
    let roots = vec![
        study("one", vec![node(first.clone(), "First", vec![])]),
        study("two", vec![node(second.clone(), "Second", vec![])]),
    ];
    let first = RowKey(vec![roots[0].target.clone(), first]);
    let second = RowKey(vec![roots[1].target.clone(), second]);
    (roots, first, second)
}

#[test]
fn only_the_project_of_the_open_page_starts_unfolded() {
    let (roots, first, second) = two_projects();
    let view = View {
        current: Some(second.clone()),
        ..View::default()
    };
    let rows = VisibleRows::new(&roots, Lang(false), &view);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.rank(&first), None);
    assert_eq!(rows.rank(&second), Some(2));
}

#[test]
fn without_an_open_page_row_the_first_project_is_unfolded() {
    let (roots, first, second) = two_projects();
    let rows = VisibleRows::new(&roots, Lang(false), &View::default());
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.rank(&first), Some(1));
    assert_eq!(rows.rank(&second), None);
}

#[test]
fn an_open_page_without_a_row_unfolds_its_own_project_and_no_other() {
    let (roots, first, second) = two_projects();
    let view = View {
        home: Some(RowKey(vec![roots[1].target.clone()])),
        ..View::default()
    };
    let rows = VisibleRows::new(&roots, Lang(false), &view);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.rank(&first), None);
    assert_eq!(rows.rank(&second), Some(2));

    // A page of no project unfolds none.
    let view = View {
        home: Some(RowKey::default()),
        ..View::default()
    };
    assert_eq!(VisibleRows::new(&roots, Lang(false), &view).len(), 2);
}

#[test]
fn a_fold_by_hand_and_collapse_all_win_over_the_open_page() {
    let (roots, _, second) = two_projects();
    let current = View {
        current: Some(second.clone()),
        ..View::default()
    };

    let mut folded = current.clone();
    folded.set_open(RowKey(vec![roots[1].target.clone()]), false);
    let rows = VisibleRows::new(&roots, Lang(false), &folded);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.rank(&second), None);

    let mut collapsed = current;
    collapsed.collapse_all = true;
    let rows = VisibleRows::new(&roots, Lang(false), &collapsed);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.rank(&second), None);
}
