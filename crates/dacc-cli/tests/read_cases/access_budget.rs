//! Потолок ответов читающих команд слоя доступа (RFC-0004, решение 73, работа
//! w-access-budgets): show, refs, find, brief и where отвечают не больше 8192
//! байт в тексте и в JSON; усечение названо (`shown X of Y …` и поля `shown`,
//! `total`, `truncated`), `total` — настоящее число, а `--full` потолок снимает.
//! Фикстуры синтетические, кириллические: байтов втрое больше символов.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 8 мест на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::{Run, TempRepo};

const LIMIT: usize = 8192;
/// Работ-держателей в большом реестре: каждая названа решением 900 и решением
/// 0100, а в заголовке несёт слово `needle`.
const HOLDERS: usize = 600;
/// Решений, цитирующих якорь `plan-ir`.
const CITERS: usize = 300;
/// Строк в длинной записи ревью.
const LINES: usize = 500;

fn line_of(index: usize) -> String {
    format!("    строка {index:04} — длинная русская строка записи ревью для счёта байтов\n")
}

/// Реестр с длинной записью, 600 работами-держателями и 300 решениями.
fn big_registry(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/thrust/t-001.rs",
        "dacc_work::thrust!(\"t-001\",\n    title: NonEmptyStr::new(\"Первое направление\"),\n    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(\"s-001\",\n    title: NonEmptyStr::new(\"Первый срез\"),\n    thrust: crate::thrust::t_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s_001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write(
        "doc/adr/adr-2026-900.rs",
        "adr!(title: \"Цель связей\", status: DocStatus::Active,);\n",
    );
    for i in 0..HOLDERS {
        repo.write(
            &format!("doc/work/w-holder-{i:04}.rs"),
            &format!(
                "dacc_work::work!(\"w-holder-{i:04}\",\n    title: NonEmptyStr::new(\"Работа-держатель номер {i}: needle {}\"),\n    slice: crate::slice::s_001,\n    origin: WorkOrigin::Decision(crate::adr::adr_2026_900),\n    taxon: taxon!(Subsystem, Cli),\n    guard: crate::adr::adr_2026_0100,\n);\n",
                "ж".repeat(30)
            ),
        );
    }
    for i in 0..CITERS {
        repo.write(
            &format!("doc/adr/adr-2026-{:04}.rs", 100 + i),
            &format!(
                "adr!(title: \"Решение номер {i} о якоре {}\", status: DocStatus::Active,\n    context: r\"ссылка [plan-ir]\",);\n",
                "я".repeat(30)
            ),
        );
    }
    let review: String = (0..LINES).map(line_of).collect();
    repo.write("doc/review/v-long.rs", &format!("review!(\n{review});\n"));
    repo.write(
        "doc/review/v-small.rs",
        "review!(\n    title: \"Малая запись\",\n);\n",
    );
    repo.write(
        "src/lib.rs",
        "#[doc_anchor(id = \"plan-ir\")]\npub struct PlanIr;\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): большой реестр"]);
    repo
}

/// Ответ уложился в потолок в байтах, не разрезал символ и разбирается как один
/// объект JSON, когда он машинный.
fn sound(run: &Run, json: bool) {
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.len() <= LIMIT,
        "ответ длиной {} байт\n{}",
        run.stdout.len(),
        run.stdout.chars().take(300).collect::<String>()
    );
    assert!(!run.stdout.contains('\u{fffd}'), "символ разрезан");
    if json {
        parse(&run.stdout);
    }
}

fn number(value: &Json) -> usize {
    value.number().expect("число")
}

/// Поля усечения машинного ответа: показано, всего, признак.
fn cut(json: &Json) -> (usize, usize, bool) {
    (
        number(json.get("shown")),
        number(json.get("total")),
        json.get("truncated").flag(),
    )
}

/// Число в строке `shown X of Y <unit>…` последней строки текста.
fn footer(run: &Run, unit: &str) -> (usize, usize) {
    let last = run.stdout.lines().last().unwrap_or_default();
    let rest = last
        .strip_prefix("shown ")
        .unwrap_or_else(|| panic!("последняя строка не называет усечения: {last:?}"));
    let (shown, rest) = rest.split_once(" of ").expect("shown X of Y");
    let (total, tail) = rest.split_once(' ').expect("число после of");
    assert!(tail.starts_with(unit), "{last:?}");
    (shown.parse().expect("X"), total.parse().expect("Y"))
}

#[test]
fn show_cuts_a_long_record_at_a_line_and_names_the_dropped_lines() {
    let repo = big_registry("budget-show");
    let text = repo.tool(&["show", "v-long"]);
    sound(&text, false);
    let (shown, total) = footer(&text, "lines (");
    assert_eq!(total, LINES + 2, "{}", text.output());
    let last = text.stdout.lines().last().unwrap_or_default();
    assert!(
        last.contains(&format!("({} dropped)", total - shown)),
        "{last}"
    );
    assert!(last.ends_with("cargo dacc show v-long --full"), "{last}");
    // Показаны первые строки записи целиком, а не обрывок строки.
    let kept = text
        .stdout
        .matches(" — длинная русская строка записи ревью для счёта байтов\n")
        .count();
    assert_eq!(kept, shown - 1, "{}", text.output());
    assert!(text.stdout.contains(&line_of(0)));
    assert!(!text.stdout.contains(&line_of(LINES - 1)));

    let json = repo.tool(&["show", "v-long", "--format", "json"]);
    sound(&json, true);
    let answer = parse(&json.stdout);
    let (shown, total, truncated) = cut(&answer);
    assert_eq!(total, LINES + 2);
    assert!(truncated && shown > 0 && shown < total);
    // Поле text — первые shown строк записи: граница строки, ни байтом дальше.
    let kept = answer.get("text").text();
    assert_eq!(kept.lines().count(), shown);
    assert!(kept.ends_with('\n') && kept.starts_with("review!(\n"));
    assert!(kept.contains(&line_of(0)));

    let all = repo.tool(&["show", "v-long", "--full"]);
    assert_eq!(all.code, 0);
    assert!(all.stdout.contains(&line_of(LINES - 1)) && all.stdout.len() > LIMIT);
    assert!(!all.stdout.contains("shown "), "полный ответ без подвала");
    let all = parse(
        &repo
            .tool(&["show", "v-long", "--full", "--format", "json"])
            .stdout,
    );
    assert_eq!(cut(&all), (LINES + 2, LINES + 2, false));
    assert!(all.get("text").text().contains(&line_of(LINES - 1)));
}

#[test]
fn a_small_record_is_not_marked_truncated() {
    let repo = big_registry("budget-small");
    let text = repo.tool(&["show", "v-small"]);
    sound(&text, false);
    assert!(!text.stdout.contains("shown "), "{}", text.output());
    let answer = parse(&repo.tool(&["show", "v-small", "--format", "json"]).stdout);
    assert_eq!(cut(&answer), (3, 3, false));
}

#[test]
fn find_counts_its_matches_and_asks_for_a_narrower_query() {
    let repo = big_registry("budget-find");
    let text = repo.tool(&["find", "needle"]);
    sound(&text, false);
    let (shown, total) = footer(&text, "matches");
    assert_eq!(total, HOLDERS);
    assert_eq!(text.stdout.matches("work w-holder-").count(), shown);
    let last = text.stdout.lines().last().unwrap_or_default();
    assert!(last.contains("narrower query"), "{last}");
    assert!(!last.contains("--full"), "подсказка по умолчанию: {last}");

    let json = repo.tool(&["find", "needle", "--format", "json"]);
    sound(&json, true);
    let answer = parse(&json.stdout);
    let (shown, total, truncated) = cut(&answer);
    assert!(truncated && total == HOLDERS && shown < total);
    let ids = answer.get("matches").column("id");
    assert_eq!(ids.len(), shown);
    for (index, id) in ids.iter().enumerate() {
        assert_eq!(*id, format!("w-holder-{index:04}"));
    }

    let all = parse(
        &repo
            .tool(&["find", "needle", "--full", "--format", "json"])
            .stdout,
    );
    assert_eq!(cut(&all), (HOLDERS, HOLDERS, false));
    assert_eq!(all.get("matches").list().len(), HOLDERS);
    // Узкий запрос влезает целиком и не помечен.
    let narrow = parse(
        &repo
            .tool(&["find", "w-holder-0042", "--format", "json"])
            .stdout,
    );
    assert_eq!(cut(&narrow), (1, 1, false));
}

#[test]
fn refs_counts_its_links_truthfully() {
    let repo = big_registry("budget-refs");
    let text = repo.tool(&["refs", "adr-2026-900"]);
    sound(&text, false);
    let (shown, total) = footer(&text, "links");
    assert_eq!(total, HOLDERS);
    assert_eq!(text.stdout.matches("  <- work w-holder-").count(), shown);
    assert!(text.stdout.starts_with("record adr-2026-900\n"));
    assert!(text
        .stdout
        .ends_with("cargo dacc refs adr-2026-900 --full\n"));

    let json = repo.tool(&["refs", "adr-2026-900", "--format", "json"]);
    sound(&json, true);
    let answer = parse(&json.stdout);
    let (shown, total, truncated) = cut(&answer);
    assert!(truncated && total == HOLDERS && shown < total);
    let links = answer.get("outgoing").list().len()
        + answer.get("incoming").list().len()
        + answer.get("code").list().len();
    assert_eq!(links, shown);

    let all = parse(
        &repo
            .tool(&["refs", "adr-2026-900", "--full", "--format", "json"])
            .stdout,
    );
    assert_eq!(cut(&all), (HOLDERS, HOLDERS, false));
    assert_eq!(all.get("incoming").list().len(), HOLDERS);
}

#[test]
fn brief_counts_its_entries_truthfully() {
    let repo = big_registry("budget-brief");
    // Направление, открытый срез и открытые работы: 600 держателей и w-001.
    let entries = 1 + 1 + HOLDERS + 1;
    let text = repo.tool(&["brief"]);
    sound(&text, false);
    let (shown, total) = footer(&text, "entries");
    assert_eq!(total, entries);
    // Направление, срез и w-001 идут раньше держателей.
    assert_eq!(text.stdout.matches("  w-holder-").count(), shown - 3);

    let json = repo.tool(&["brief", "--format", "json"]);
    sound(&json, true);
    let answer = parse(&json.stdout);
    let (shown, total, truncated) = cut(&answer);
    assert!(truncated && total == entries && shown < total);
    let listed = answer.get("thrusts").list().len()
        + answer.get("open_slices").list().len()
        + answer.get("open_works").list().len();
    assert_eq!(listed, shown);

    let all = parse(&repo.tool(&["brief", "--full", "--format", "json"]).stdout);
    assert_eq!(cut(&all), (entries, entries, false));
    assert_eq!(all.get("open_works").list().len(), HOLDERS + 1);
}

#[test]
fn where_counts_its_entries_in_every_format() {
    let repo = big_registry("budget-where");
    // Якорь, 300 решений, цитирующих его, и 600 работ, называющих решение 0100.
    let entries = 1 + CITERS + HOLDERS;
    let text = repo.tool(&["where", "--file", "src/lib.rs"]);
    sound(&text, false);
    let (shown, total) = footer(&text, "entries");
    assert_eq!(total, entries);
    let listed = 1
        + text.stdout.matches("\n  decision adr-2026-").count()
        + text.stdout.matches("\n  w-holder-").count();
    assert_eq!(listed, shown);

    let json = repo.tool(&["where", "--file", "src/lib.rs", "--format", "json"]);
    sound(&json, true);
    let answer = parse(&json.stdout);
    let (shown, total, truncated) = cut(&answer);
    assert!(truncated && total == entries && shown < total);
    let listed = ["anchors", "documents", "invariants", "works"]
        .iter()
        .map(|part| answer.get(part).list().len())
        .sum::<usize>();
    assert_eq!(listed, shown);

    let xml = repo.tool(&["where", "--file", "src/lib.rs", "--format", "xml"]);
    sound(&xml, false);
    assert!(
        xml.stdout.contains("<truncated shown=\""),
        "{}",
        xml.output()
    );
    assert!(xml.stdout.contains(&format!("total=\"{entries}\"")));

    let all = parse(
        &repo
            .tool(&[
                "where",
                "--file",
                "src/lib.rs",
                "--full",
                "--format",
                "json",
            ])
            .stdout,
    );
    assert_eq!(cut(&all), (entries, entries, false));
    assert_eq!(all.get("documents").list().len(), CITERS);
}

/// Флаг `--full` есть только там, где потолок: у команд со своим потолком
/// (map, ls, state) он — неизвестный аргумент, а не молчаливо принятое слово.
#[test]
fn the_flag_full_is_known_only_where_the_cap_is() {
    let repo = big_registry("budget-flag");
    for args in [
        &["map", "--full"][..],
        &["ls", "work", "--full"],
        &["state", "--full"],
        &["rules", "--full"],
    ] {
        let run = repo.tool(args);
        assert_ne!(run.code, 0, "{args:?}: {}", run.output());
        assert!(
            run.output().contains("--full"),
            "{args:?}: {}",
            run.output()
        );
    }
}

/// Инвариант RFC-0004 «ответ читающей команды слоя доступа не превышает её
/// бюджета в байтах; усечение явное» исполняется (работа w-access-budgets): на
/// большом реестре каждая команда в каждом формате отвечает не больше 8192 байт,
/// называет усечение, а общая мера (shown, total, truncated) согласована.
#[dacc_derive::doc_anchor(id = "access-budget-enforced")]
#[test]
fn every_reading_command_answers_within_its_budget_and_names_the_cut() {
    let repo = big_registry("budget-invariant");
    let commands: [&[&str]; 5] = [
        &["show", "v-long"],
        &["refs", "adr-2026-900"],
        &["find", "needle"],
        &["brief"],
        &["where", "--file", "src/lib.rs"],
    ];
    for command in commands {
        let text = repo.tool(command);
        sound(&text, false);
        assert!(
            text.stdout
                .lines()
                .last()
                .is_some_and(|line| line.starts_with("shown ")),
            "{command:?}: усечение не названо\n{}",
            text.output()
        );
        let mut args = command.to_vec();
        args.extend(["--format", "json"]);
        let json = repo.tool(&args);
        sound(&json, true);
        let (shown, total, truncated) = cut(&parse(&json.stdout));
        assert!(truncated && shown < total, "{command:?}");
    }
}
