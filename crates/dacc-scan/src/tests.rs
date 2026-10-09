//! Тесты скана: разметка, порождение и сверка записей.

/// Охрана класса дефектов «проверка проглочена комментарием»: в порождённом
/// модуле ни одна строка-комментарий не содержит `const _`, а каждое
/// `const _: () = assert!` начинает свою строку (отступ допустим). Литерал `\\n` вместо `\n`
/// склеивал комментарий с утверждением, и компилятор его не вычислял.
pub(crate) fn assert_no_swallowed_checks(name: &str, code: &str) {
    for (number, line) in code.lines().enumerate() {
        assert!(
            !(line.trim_start().starts_with("//") && line.contains("const _")),
            "{name}:{}: a `const _` check is swallowed by a comment: {line}",
            number + 1
        );
    }
    for (offset, _) in code.match_indices("const _: () = assert!") {
        let line_start = code[..offset].rfind('\n').map_or(0, |at| at + 1);
        assert!(
            code[line_start..offset].trim().is_empty(),
            "{name}: an assertion at offset {offset} does not start its own line"
        );
    }
}

mod cases {
    use super::super::*;

    const SAMPLE: &str = r#"
        use dacc_knowledge::DocStatus;
        dacc_knowledge::adr!(
            title: "Прямая передача плана",
            status: DocStatus::Active,
        );
    "#;

    #[test]
    fn extracts_status_and_slug() {
        let d = parse_decision(SAMPLE, "adr-direct-plan").unwrap();
        assert_eq!(d.slug, "adr-direct-plan");
        assert_eq!(d.status, Status::Active);
    }

    #[test]
    fn rejects_non_slug_file_name() {
        let err = parse_decision(SAMPLE, "ADR-2026-001").unwrap_err();
        assert!(err.to_string().contains("slug id"), "{err}");
    }

    /// Атака на инвариант «ссылка на живое решение из позиции замещённое»:
    /// модуль superseded держит только замещённые решения.
    #[dacc_derive::doc_anchor(id = "superseded-module-enforced")]
    #[test]
    fn superseded_module_holds_only_superseded() {
        let ds = vec![
            ScannedSlug {
                slug: "adr-text-sql-path".into(),
                status: Status::SupersededBy,
                file: "/x/adr-text-sql-path.rs".into(),
            },
            ScannedSlug {
                slug: "adr-direct-plan".into(),
                status: Status::Active,
                file: "/x/adr-direct-plan.rs".into(),
            },
        ];
        let out = emit_refs(&ds);
        assert!(out.contains("pub const adr_text_sql_path: SupersededRef"));
        assert!(!out.contains("pub const adr_direct_plan: SupersededRef"));
        assert!(out.contains("pub const adr_direct_plan: AdrRef"));
    }

    #[test]
    fn emitted_code_cross_checks_scan_against_compiler() {
        let ds = vec![
            ScannedSlug {
                slug: "adr-text-sql-path".into(),
                status: Status::SupersededBy,
                file: "/x/adr-text-sql-path.rs".into(),
            },
            ScannedSlug {
                slug: "adr-direct-plan".into(),
                status: Status::Active,
                file: "/x/adr-direct-plan.rs".into(),
            },
        ];
        let out = emit_refs(&ds);
        super::assert_no_swallowed_checks("adr", &out);
        assert!(out.contains("assert!(matches!(adr_text_sql_path::DECISION.status"));
        assert!(out.contains("assert!(!matches!(adr_direct_plan::DECISION.status"));
    }

    /// Выводимое порождается сканом (работа w-derived-prose): номера со
    /// следующим свободным, статусы со сверкой с компилятором и счётчики —
    /// вместо того чтобы считать их вручную через git log и grep.
    /// Атака на инвариант «классификация сверяется компилятором»:
    /// порождённые константы классификации совпадают со статусом записи.
    #[dacc_derive::doc_anchor(id = "classification-const-enforced")]
    #[test]
    fn emit_derived_derives_ordinals_statuses_and_counts() {
        let ds = vec![
            ScannedSlug {
                slug: "adr-2026-001".into(),
                status: Status::Active,
                file: "/x/adr-2026-001.rs".into(),
            },
            ScannedSlug {
                slug: "adr-2026-002".into(),
                status: Status::SupersededBy,
                file: "/x/adr-2026-002.rs".into(),
            },
        ];
        let specs = vec![ScannedSlug {
            slug: "rfc-2026-001".into(),
            status: Status::Active,
            file: "/x/rfc-2026-001.rs".into(),
        }];
        let out = emit_derived(&ds, &specs);
        super::assert_no_swallowed_checks("derived", &out);
        assert!(out.contains("pub const adr_2026_002: u16 = 2;"), "{out}");
        assert!(out.contains("pub const NEXT_ADR_2026: u16 = 3;"), "{out}");
        assert!(out.contains("pub const NEXT_RFC_2026: u16 = 2;"), "{out}");
        assert!(
            out.contains("const SERIES_ADR_2026: &[u16] = &[1, 2];"),
            "{out}"
        );
        assert!(out.contains("contiguous(SERIES_ADR_2026)"), "{out}");
        assert!(
            out.contains("pub const adr_2026_002: Status = Status::SupersededBy;"),
            "{out}"
        );
        assert!(out.contains("adr_2026_002::DECISION.status"), "{out}");
        assert!(out.contains("rfc_2026_001::SPEC.status"), "{out}");
        assert!(
            out.contains("pub const DECISIONS_SUPERSEDED: usize = 1;"),
            "{out}"
        );
        assert!(out.contains("pub const SPECS_ACTIVE: usize = 1;"), "{out}");
        assert!(out.contains("pub const DERIVED_BY_SCAN"), "{out}");
        assert!(out.contains("pub const PROSE_UNDER_REVIEW"), "{out}");
    }

    /// Slug без числового номера серии его не порождает: номер живёт только
    /// там, где он есть в идентификаторе.
    #[test]
    fn emit_derived_leaves_unnumbered_slugs_without_ordinals() {
        let ds = vec![ScannedSlug {
            slug: "adr-direct-plan".into(),
            status: Status::Active,
            file: "/x/adr-direct-plan.rs".into(),
        }];
        let out = emit_derived(&ds, &[]);
        assert!(!out.contains("NEXT_"), "{out}");
        assert!(
            out.contains("pub const adr_direct_plan: Status = Status::Active;"),
            "{out}"
        );
    }

    /// Каталог реестра во временной папке: имя файла → содержимое.
    fn registry(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-scan-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

    /// Позитивный контроль для атак ниже: корректный каталог принимается.
    #[test]
    fn accepts_slug_registry() {
        let dir = registry(
            "ok",
            &[
                ("adr-direct-plan.rs", ACTIVE),
                ("adr-text-sql-path.rs", ACTIVE),
            ],
        );
        assert_eq!(scan_decisions(&dir).unwrap().len(), 2);
    }

    /// Атака E2 в слое знания: подчёркивание в slug запрещено, иначе два
    /// имени (`adr-text-sql` и `adr_text_sql`) дали бы одну константу.
    #[test]
    fn rejects_underscore_in_slug() {
        let dir = registry("underscore", &[("adr_text_sql_path.rs", ACTIVE)]);
        let err = scan_decisions(&dir).expect_err("slug с подчёркиванием принят");
        assert!(err.to_string().contains("slug id"), "{err}");
    }

    /// Имя файла с заглавными буквами не является slug.
    #[test]
    fn rejects_uppercase_file_name() {
        let dir = registry("upper", &[("ADR-2026-001.rs", ACTIVE)]);
        let err = scan_decisions(&dir).expect_err("файл с заглавными принят");
        assert!(err.to_string().contains("slug id"), "{err}");
    }

    /// Атака E1 в обход закрытого поля: конструктор скана, вызванный в реестре руками.
    /// Атака на инвариант «ссылку нельзя собрать конструктором»: конструктор
    /// скана в тексте реестра отвергается, а не превращается в ссылку.
    #[dacc_derive::doc_anchor(id = "scan-constructor-rejected")]
    #[test]
    fn rejects_scan_constructor_in_registry_text() {
        let text = "dacc_knowledge::adr!(status: DocStatus::SupersededBy(dacc_core::AdrRef::__from_scan(\"adr-2026-002\")),);";
        let err = parse_decision(text, "adr-2026-001").expect_err("ручной __from_scan принят");
        assert!(err.to_string().contains("__from_scan"), "{err}");
    }

    /// Решение 24: извлекается только форма `` `[id]` ``; свободное упоминание
    /// имени символа и иная скобочная форма ссылкой не являются.
    #[test]
    fn extracts_inline_links_and_ignores_free_mentions() {
        let text = "Форма `[plan-ir]` и свободное упоминание plan_ir, а ещё `[hdr]` и `[Plan-IR]`.";
        let links = extract_inline_links(text);
        assert_eq!(links, vec!["plan-ir".to_owned(), "hdr".to_owned()]);
    }

    /// Решение 24: ссылка на несуществующий якорь — отказ сборки.
    #[test]
    fn inline_link_to_unmarked_anchor_is_refused() {
        let anchors: HashSet<&str> = ["plan-ir"].into_iter().collect();
        let err = check_inline_links("Ссылка `[hdr]` не туда.", "a.rs", &anchors).unwrap_err();
        assert!(err.to_string().contains("hdr"), "{err}");
    }

    /// Решение 24: удаление разметки ломает ссылку — та же ссылка, которая
    /// резолвилась при разметке, становится отказом, когда якорь исчезает.
    #[test]
    fn removing_markup_breaks_the_link() {
        let with_anchor: HashSet<&str> = ["plan-ir"].into_iter().collect();
        assert!(check_inline_links("Ссылка `[plan-ir]`.", "a.rs", &with_anchor).is_ok());

        let without_anchor: HashSet<&str> = HashSet::new();
        let err = check_inline_links("Ссылка `[plan-ir]`.", "a.rs", &without_anchor).unwrap_err();
        assert!(err.to_string().contains("plan-ir"), "{err}");
    }

    /// Решение 24: свободное упоминание имени символа (без формы ссылки) не
    /// проверяется и отказа не даёт.
    #[test]
    fn free_mention_of_a_symbol_is_not_checked() {
        let anchors: HashSet<&str> = HashSet::new();
        assert!(
            check_inline_links("Упоминание plan_ir без формы ссылки.", "a.rs", &anchors).is_ok()
        );
    }

    /// Снимок порождаемого текста: весь он английский (решение 22).
    ///
    /// Порождённый код попадает на страницы `cargo doc` чужого реестра, и
    /// кириллица там — смешение языков у стороннего потребителя. Контроль
    /// краснеет на возврат русского текста в любую из порождаемых форм:
    /// шапку, документацию, сообщения константных проверок.
    #[test]
    fn generated_text_carries_no_cyrillic() {
        let ds = vec![
            ScannedSlug {
                slug: "adr-text-sql-path".into(),
                status: Status::SupersededBy,
                file: "/x/adr-text-sql-path.rs".into(),
            },
            ScannedSlug {
                slug: "adr-direct-plan".into(),
                status: Status::Active,
                file: "/x/adr-direct-plan.rs".into(),
            },
        ];
        let work = vec![ScannedSlug {
            slug: "w-001".into(),

            status: Status::Draft,
            file: "/x/w-001.rs".into(),
        }];
        // Проверка до начала работы — нарушение автомата, закрытый срез при
        // незавершённой работе — константная проверка: оба пути порождают
        // сообщение, половина которого приходит из dacc-journal.
        let events = [
            dacc_journal::Event::new(
                dacc_journal::Subject::Work("w-001".to_owned()),
                "2026-09-11T03:15:01Z".to_owned(),
                dacc_journal::Kind::Gate {
                    gate: "commit".into(),
                    tree: "a".repeat(40),
                    verdict: dacc_journal::GateVerdict::Prose("ok".into()),
                },
            ),
            dacc_journal::Event::new(
                dacc_journal::Subject::Slice("s-003".to_owned()),
                "2026-09-11T03:15:02Z".to_owned(),
                dacc_journal::Kind::Closed,
            ),
        ];
        // Нечитаемый файл события: причина приходит из разбора формата.
        let unreadable = dacc_journal::parse_event("w-001/x.toml", "[table]\n").unwrap_err();
        let found =
            anchors::anchors_in_file("#[doc_anchor(id = \"plan-ir\")]\npub struct P;\n", "p.rs")
                .unwrap();

        let journal_code = journal::emit_journal(&events, &[unreadable], &work);
        assert!(
            journal_code.contains("compile_error!"),
            "снимок перестал покрывать нарушения журнала: {journal_code}"
        );

        let generated = [
            emit_refs(&ds),
            emit_spec_refs(&ds),
            plan::emit_plan(&work, &plan::THRUSTS),
            plan::emit_plan(&work, &plan::SLICES),
            plan::emit_plan(&work, &plan::WORK),
            plan::emit_work_checks(&work),
            journal_code,
            anchors::emit_anchor_refs(&found),
        ];
        for text in &generated {
            let cyrillic = text.chars().find(|c| matches!(c, '\u{0400}'..='\u{04FF}'));
            assert!(cyrillic.is_none(), "кириллица в порождённом коде: {text}");
        }
    }

    /// Контроль к атаке выше: упоминание конструктора в прозе решения —
    /// строковый литерал, а не вызов, и отвергаться не должно.
    #[test]
    fn mention_in_prose_is_not_a_bypass() {
        let text = "dacc_knowledge::adr!(status: DocStatus::Active, context: r#\"вызов __from_scan руками запрещён\"#,);";
        assert!(parse_decision(text, "adr-2026-001").is_ok());
    }

    /// Anti-vacuity: порождённый код без конструктора скана — протухший
    /// паттерн поиска обхода, а не чистое дерево.
    #[test]
    fn a_dead_bypass_pattern_is_refused() {
        assert!(check_bypass_patterns_live("no constructor here").is_err());
        assert!(check_bypass_patterns_live("AdrRef::__from_scan(\"adr-x\")").is_ok());
    }

    /// Способ исправления есть у каждого нарушения: подсказка «как чинить»
    /// невыразимо отсутствует, и она входит в сообщение.
    #[test]
    fn every_scan_error_names_its_fix() {
        let errors: [ScanError; 8] = [
            ScanError::Io("x".into()),
            ScanError::Parse {
                file: "f.rs".into(),
                detail: "d".into(),
            },
            ScanError::IdMismatch {
                file: "f.rs".into(),
                declared: "w-b".into(),
                expected: "w-a".into(),
            },
            ScanError::Bypass {
                file: "f.rs".into(),
                ident: "i".into(),
            },
            ScanError::Import {
                file: "f.rs".into(),
                construct: "include!".into(),
            },
            ScanError::Anchor {
                file: "f.rs".into(),
                line: 1,
                detail: "d".into(),
            },
            ScanError::InlineLink {
                file: "f.rs".into(),
                detail: "d".into(),
            },
            ScanError::DeadPattern { ident: "i".into() },
        ];
        for error in errors {
            assert!(!error.fix().trim().is_empty(), "{error}: fix is empty");
            assert!(error.to_string().contains("fix:"), "{}", error);
        }
    }

    /// Отрицательные сценарии — удалённый якорь, дубликат идентификатора и
    /// устаревшая ссылка — пойманы, и каждый называет способ исправления.
    #[test]
    fn negative_scenarios_name_the_fix() {
        // Удалённый якорь: инлайн-ссылка прозы на неразмеченный символ.
        let mut anchors = HashSet::new();
        anchors.insert("plan-ir");
        let err = check_inline_links("проза `[missing-anchor]`", "f.rs", &anchors).unwrap_err();
        assert!(err.to_string().contains("fix:"), "{err}");

        // Устаревшая ссылка: конструктор скана, вызванный руками в реестре.
        let text =
            "dacc_knowledge::adr!(status: DocStatus::SupersededBy(dacc_core::AdrRef::__from_scan(\"adr-2026-002\")),);";
        let err = parse_decision(text, "adr-x").unwrap_err();
        assert!(err.to_string().contains("fix:"), "{err}");

        // Дубликат идентификатора: один id разметки в двух местах.
        let dir = std::env::temp_dir().join(format!("dacc-neg-{}", std::process::id()));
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
        let err = anchors::scan_anchors(&[&dir]).unwrap_err();
        assert!(err.to_string().contains("fix:"), "{err}");
    }

    /// Точка входа раскладки (решение 27): пишет все порождённые файлы реестра.
    #[test]
    fn emit_registry_writes_all_generated_files() {
        let root = std::env::temp_dir().join(format!("dacc-registry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in [
            "adr",
            "rfc",
            "thrust",
            "slice",
            "work",
            "obligation",
            "limitation",
            "upgrade",
            "invariant",
            "review",
            "guarantee",
            "level",
            "admission",
            "journal",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).unwrap();
        let out = root.join("out");
        fs::create_dir_all(&out).unwrap();

        emit_registry(&root, &[], &out).unwrap();

        for name in [
            "adr.rs",
            "rfc.rs",
            "derived.rs",
            "plan.rs",
            "journal.rs",
            "commit.rs",
        ] {
            assert!(out.join(name).is_file(), "{name} is missing");
        }
        // Охрана на каждом порождённом модуле раскладки, а не на избранных.
        for entry in fs::read_dir(&out).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "rs") {
                let code = fs::read_to_string(&path).unwrap();
                super::assert_no_swallowed_checks(&path.display().to_string(), &code);
            }
        }
        let adr = fs::read_to_string(out.join("adr.rs")).unwrap();
        assert!(adr.contains("adr_direct_plan"), "{adr}");
    }
}
