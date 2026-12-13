use super::*;
#[test]
fn localization_contracts_are_owned_by_rust() {
    assert!(
        !Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/test_i18n_catalogs.py")
            .exists()
    );
}

#[test]
fn catalog_ids_are_unique_valid_and_have_matching_translations_and_placeholders() {
    let en = catalog(EN);
    let ko = catalog(KO);
    assert!(serde_json::from_str::<UniqueCatalog>(r#"{"same":"a","same":"b"}"#).is_err());
    assert_eq!(en.keys().collect::<Vec<_>>(), ko.keys().collect::<Vec<_>>());
    for (id, english) in &en {
        assert!(valid_id(id), "invalid message ID: {id}");
        assert!(!ko[id].is_empty(), "empty Korean translation: {id}");
        assert_eq!(placeholders(english), placeholders(&ko[id]), "{id}");
    }
}

#[test]
fn every_explicit_source_reference_has_a_catalog_entry() {
    let ids = catalog(EN);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("src/ui.rs")];
    source_files(&root.join("src/ui"), &mut files);
    let mut errors = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        check_source_refs(&source, &path, &ids, &mut errors);
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn visible_static_ui_text_has_localized_bindings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
    for page in ["startup.html", "room.html", "mcp.html"] {
        let source = fs::read_to_string(root.join(page)).unwrap();
        let errors = static_markup_errors(&source);
        assert!(errors.is_empty(), "{page}: {}", errors.join(" | "));
    }
}

#[test]
fn legacy_content_matching_helpers_are_gone() {
    let source =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui/i18n.js")).unwrap();
    assert!(!source.contains("acSwap"));
    assert!(!source.contains("acInvert"));
    assert!(
        !Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/ui/i18n_ko.js")
            .exists()
    );
}
