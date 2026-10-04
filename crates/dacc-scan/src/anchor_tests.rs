//! Тесты скана разметки: обход элементов, режимы и разбор атрибута.

mod cases {
    use super::super::*;

    const SRC: &str = r#"
#[doc_anchor(id = "plan-ir", mode = "snippet")]
pub struct PlanIR {
    pub steps: Vec<PlanStep>,
}

pub mod inner {
    #[doc_anchor(id = "nested-thing")]
    pub const LIMIT: u32 = 10;
}

impl PlanIR {
    #[doc_anchor(id = "plan-validate")]
    pub fn validate(&self) -> bool { !self.steps.is_empty() }
}
"#;

    #[test]
    fn finds_top_level_nested_and_impl_anchors() {
        let found = anchors_in_file(SRC, "plan.rs").unwrap();
        let ids: Vec<_> = found.iter().map(|a| a.id.as_str()).collect();
        assert!(ids.contains(&"plan-ir"), "разметка верхнего уровня");
        assert!(
            ids.contains(&"nested-thing"),
            "разметка во вложенном модуле"
        );
        assert!(
            ids.contains(&"plan-validate"),
            "разметка на методе внутри impl"
        );
    }

    #[test]
    fn identifier_is_snake_case_of_id() {
        let found = anchors_in_file(SRC, "plan.rs").unwrap();
        let a = found.iter().find(|a| a.id == "plan-ir").unwrap();
        assert_eq!(a.ident, "plan_ir");
        assert_eq!(a.mode, AnchorMode::Snippet);
    }

    /// Форма правила режима живёт в одном месте ([`ANCHOR_MODES`]): строки
    /// перечисления не записаны второй раз, а отображаются в массив порядком
    /// вариантов. Круговая проверка ловит расхождение — копию, а не находку
    /// ревью.
    #[test]
    fn anchor_mode_strings_come_from_one_place() {
        for (i, &s) in ANCHOR_MODES.iter().enumerate() {
            let mode = AnchorMode::parse(s).unwrap();
            assert_eq!(mode.as_str(), s, "режим {i} разошёлся с ANCHOR_MODES");
        }
        assert_eq!(AnchorMode::Ref.as_str(), "ref");
        assert_eq!(AnchorMode::Embed.as_str(), "embed");
        assert_eq!(AnchorMode::Snippet.as_str(), "snippet");
    }

    #[test]
    fn source_text_excludes_the_attribute_line() {
        let found = anchors_in_file(SRC, "plan.rs").unwrap();
        let a = found.iter().find(|a| a.id == "plan-ir").unwrap();
        assert!(
            a.source_text.starts_with("pub struct PlanIR"),
            "{:?}",
            a.source_text
        );
        assert!(!a.source_text.contains("doc_anchor"));
    }

    #[test]
    fn emits_one_constant_per_anchor() {
        let found = anchors_in_file(SRC, "plan.rs").unwrap();
        let out = emit_anchor_refs(&found);
        assert!(out.contains("pub const plan_ir: AnchorId = AnchorId::__from_scan(\"plan-ir\")"));
        assert!(out.contains("pub const plan_validate: AnchorId"));
    }

    /// Точка входа разметки (решение 27): скан исходников и запись модуля.
    #[test]
    fn emit_anchors_writes_the_module() {
        let root = std::env::temp_dir().join(format!("dacc-anchors-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "#[doc_anchor(id = \"plan-ir\")]\npub struct PlanIr;\n",
        )
        .unwrap();
        let out = root.join("out");
        fs::create_dir_all(&out).unwrap();

        emit_anchors(&[&root.join("src")], &out).unwrap();

        let anchors = fs::read_to_string(out.join("anchors.rs")).unwrap();
        assert!(anchors.contains("pub const plan_ir: AnchorId"), "{anchors}");
    }

    /// Атака E4: неизвестный режим молча становился `ref`.
    #[test]
    fn rejects_unknown_mode() {
        let src = "#[doc_anchor(id = \"hdr\", mode = \"snipet\")]\npub struct Hdr;\n";
        let err = anchors_in_file(src, "h.rs").expect_err("режим snipet принят");
        assert!(err.to_string().contains("snipet"), "{err}");
    }

    /// Атака E4: опечатка в ключе молча убирала разметку.
    #[test]
    fn rejects_unknown_key() {
        let src = "#[doc_anchor(idd = \"hdr\")]\npub struct Hdr;\n";
        let err = anchors_in_file(src, "h.rs").expect_err("ключ idd принят");
        assert!(err.to_string().contains("idd"), "{err}");
    }

    /// Идентификатор, не отображаемый в имя константы, давал нечитаемую
    /// ошибку в порождённом файле вместо ошибки на месте разметки.
    #[test]
    fn rejects_id_that_cannot_be_a_constant() {
        for bad in ["2pc-commit", "plan.ir", "type", "Plan-IR"] {
            let src = format!("#[doc_anchor(id = \"{bad}\")]\npub struct X;\n");
            assert!(anchors_in_file(&src, "x.rs").is_err(), "id {bad:?} принят");
        }
    }

    /// Фрагмент начинается с самого элемента, а не с doc-комментария
    /// или строки атрибута.
    #[test]
    fn source_text_starts_at_item_after_doc_comment() {
        let src =
            "/// Заголовок.\n#[doc_anchor(id = \"hdr\")]\npub struct Hdr {\n    pub v: u8,\n}\n";
        let a = &anchors_in_file(src, "h.rs").unwrap()[0];
        assert_eq!(a.line_start, 3, "{:?}", a.source_text);
        assert!(
            a.source_text.starts_with("pub struct Hdr"),
            "{:?}",
            a.source_text
        );
    }

    /// Разметка на методе трейта, константе в impl и элементе внутри
    /// функции видна скану: компилятор допускает атрибут во всех трёх местах.
    #[test]
    fn finds_anchors_on_all_attributable_items() {
        let src = r#"
pub trait Codec {
    #[doc_anchor(id = "codec-encode")]
    fn encode(&self) -> Vec<u8>;
}
impl Hdr {
    #[doc_anchor(id = "hdr-size")]
    pub const SIZE: usize = 72;
}
fn outer() {
    #[doc_anchor(id = "inner-fn")]
    fn inner() {}
}
"#;
        let ids: Vec<String> = anchors_in_file(src, "c.rs")
            .unwrap()
            .into_iter()
            .map(|a| a.id)
            .collect();
        for want in ["codec-encode", "hdr-size", "inner-fn"] {
            assert!(ids.iter().any(|i| i == want), "{want} не найден: {ids:?}");
        }
    }

    /// Один идентификатор в двух местах называет оба места, а не падает
    /// нечитаемо в порождённом файле.
    #[test]
    fn rejects_same_id_in_two_places() {
        let dir = std::env::temp_dir().join(format!("dacc-anchors-dup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("a.rs"),
            "#[doc_anchor(id = \"hdr\")]\npub struct A;\n",
        )
        .unwrap();
        fs::write(
            dir.join("b.rs"),
            "#[doc_anchor(id = \"hdr\")]\npub struct B;\n",
        )
        .unwrap();
        let err = scan_anchors(&[&dir]).expect_err("один id в двух местах принят");
        assert!(err.to_string().contains("already taken"), "{err}");
    }

    /// Скан несуществующего каталога — ошибка, а не пустой успешный результат.
    #[test]
    fn missing_root_is_an_error_not_an_empty_scan() {
        let err =
            scan_anchors(&[Path::new("/nonexistent/dacc-src")]).expect_err("пустой скан принят");
        assert!(err.to_string().contains("dacc-src"), "{err}");
    }
}
