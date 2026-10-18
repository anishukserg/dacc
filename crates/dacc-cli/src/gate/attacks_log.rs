//! Разбор журнала `cargo test --doc`: число прошедших атак — только из
//! журнала, чья структура сходится (работа w-attack-count-flake).
//!
//! Журнал одного прогона — по блоку на крейт с библиотекой:
//!
//! ```text
//!    Doc-tests <крейт>
//!
//! running N tests
//! test <файл> - <элемент> (line L) - compile fail ... ok
//! test result: ok. P passed; F failed; I ignored; ...
//! ```
//!
//! У атаки в корне крейта (`//!` в lib.rs) имени элемента нет —
//! `test src/lib.rs - (line 3) - compile fail ... ok` — и она входит в счёт
//! наравне с остальными (работа w-crate-root-attacks).
//!
//! Прежний счёт брал любую строку «атака прошла» и верил всему остальному.
//! Журнал, в который писали два прогона (общий файл, усечение без дозаписи,
//! независимые смещения), оставлял после конца второго хвост первого, и число
//! на неизменном дереве расходилось с настоящим. Теперь число выдаёт только
//! журнал, где у каждого крейта один блок, строк `test` в блоке ровно столько,
//! сколько названо в `running N tests` и в итоговой строке, а вне блоков нет
//! ни строк `test`, ни итогов, ни нулевых байтов. Остальное — отказ с причиной,
//! а не молчаливая смена числа.

/// Начало блока крейта в выводе cargo.
const HEADER: &str = "   Doc-tests ";

/// Блок крейта, читаемый сейчас.
struct Block<'a> {
    name: &'a str,
    line: usize,
    /// Число из `running N tests`.
    running: Option<usize>,
    /// Строк `test <имя> ... <исход>` в блоке.
    tests: usize,
    attacks: usize,
    /// Итоговая строка `test result:` прочитана.
    done: bool,
}

impl Block<'_> {
    /// Блок закончен: итог на месте, и атаки блока отданы в счёт.
    fn finish(self) -> Result<usize, String> {
        if self.done {
            return Ok(self.attacks);
        }
        Err(format!(
            "the block of crate {} (line {}) has no result line — the log is cut or mixed with another run",
            self.name, self.line
        ))
    }

    /// Итоговая строка сходится с `running N` и со строками `test` блока.
    fn result(&mut self, line: &str, number: usize) -> Result<(), String> {
        let name = self.name;
        if self.done {
            return Err(format!(
                "line {number}: a second result line in the block of crate {name} — the log is mixed with another run"
            ));
        }
        let running = self.running.ok_or_else(|| {
            format!("line {number}: a result line before `running N tests` in the block of crate {name}")
        })?;
        let (passed, failed, ignored) = tallies(line).ok_or_else(|| {
            format!(
                "line {number}: the result line is not readable: {}",
                shown(line)
            )
        })?;
        if passed + failed + ignored != running || self.tests != running {
            return Err(format!(
                "the block of crate {name} (line {}) says {running} tests, the result line {} and the log shows {} — the log is mixed with another run",
                self.line,
                passed + failed + ignored,
                self.tests
            ));
        }
        self.done = true;
        Ok(())
    }
}

/// Число прошедших атак в журнале; `Err` — причина, по которой журналу нельзя
/// верить.
pub(super) fn passed_attacks(text: &str) -> Result<usize, String> {
    if text.contains('\0') {
        return Err("the log holds NUL bytes — two runs wrote it at different offsets".to_owned());
    }
    let mut crates: Vec<&str> = Vec::new();
    let mut open: Option<Block> = None;
    let mut attacks = 0;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if let Some(name) = line.strip_prefix(HEADER) {
            if let Some(block) = open.take() {
                attacks += block.finish()?;
            }
            let name = name.trim();
            if crates.contains(&name) {
                return Err(format!(
                    "line {number}: crate {name} has a second block — two runs wrote the log, or two workspace members share one library name"
                ));
            }
            crates.push(name);
            open = Some(Block {
                name,
                line: number,
                running: None,
                tests: 0,
                attacks: 0,
                done: false,
            });
        } else if let Some(count) = running(line) {
            let block = inside(&mut open, line, number)?;
            if block.running.replace(count).is_some() {
                return Err(format!(
                    "line {number}: a second `running` line in the block of crate {} — the log is mixed with another run",
                    block.name
                ));
            }
        } else if line.starts_with("test result: ") {
            inside(&mut open, line, number)?.result(line, number)?;
        } else if line.starts_with("test ") {
            let block = inside(&mut open, line, number)?;
            if block.done {
                return Err(format!(
                    "line {number}: a test line after the result of crate {} — the log is mixed with another run",
                    block.name
                ));
            }
            block.tests += 1;
            if is_passed_attack(line) {
                block.attacks += 1;
            }
        }
    }
    if let Some(block) = open {
        attacks += block.finish()?;
    }
    Ok(attacks)
}

/// Открытый блок для строки `line`; вне блока строка чужая.
fn inside<'a, 'b>(
    open: &'b mut Option<Block<'a>>,
    line: &str,
    number: usize,
) -> Result<&'b mut Block<'a>, String> {
    open.as_mut().ok_or_else(|| {
        format!(
            "line {number} is outside any Doc-tests block: {} — the log is mixed with another run",
            shown(line)
        )
    })
}

/// `running N test` / `running N tests`.
fn running(line: &str) -> Option<usize> {
    let rest = line.strip_prefix("running ")?;
    let (count, word) = rest.split_once(' ')?;
    if !matches!(word, "test" | "tests") {
        return None;
    }
    count.parse().ok()
}

/// Прошло, упало и пропущено из `test result: ok. P passed; F failed; I ignored; …`.
fn tallies(line: &str) -> Option<(usize, usize, usize)> {
    let (_, rest) = line.strip_prefix("test result: ")?.split_once(". ")?;
    let mut fields = rest.split("; ");
    let mut number = |word: &str| -> Option<usize> {
        fields
            .next()?
            .strip_suffix(word)?
            .strip_suffix(' ')?
            .parse()
            .ok()
    };
    Some((number("passed")?, number("failed")?, number("ignored")?))
}

/// Начало строки для сообщения: журнал может быть длинным и испорченным.
fn shown(line: &str) -> String {
    const LIMIT: usize = 80;
    let mut text: String = line.chars().take(LIMIT).collect();
    if line.chars().count() > LIMIT {
        text.push('…');
    }
    format!("`{text}`")
}

/// `test <файл> - <элемент> (line N) - compile fail ... ok`.
///
/// У doctest корня крейта (`//!` в lib.rs) путь элемента пуст, и rustdoc пишет
/// `test src/lib.rs - (line N) - compile fail ... ok` (работа
/// w-crate-root-attacks). Имя элемента — либо пусто, либо не из одних пробелов;
/// файл назван всегда.
pub(super) fn is_passed_attack(line: &str) -> bool {
    let Some(rest) = line
        .strip_prefix("test ")
        .and_then(|rest| rest.strip_suffix(" ... ok"))
    else {
        return false;
    };
    let Some(rest) = rest.strip_suffix(" - compile fail") else {
        return false;
    };
    let Some(open) = rest.rfind("(line ") else {
        return false;
    };
    let Some(number) = rest[open + "(line ".len()..].strip_suffix(')') else {
        return false;
    };
    let head = &rest[..open];
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && head.split_once(" - ").is_some_and(|(file, item)| {
            !file.is_empty() && (item.is_empty() || !item.trim().is_empty())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREFIX: &str = "   Compiling probe v0.1.0 (/tree)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.50s\n";

    /// Блок крейта: две атаки и один обычный пример.
    const BLOCK: &str = "   Doc-tests probe

running 3 tests
test src/lib.rs - probe (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok
test src/lib.rs - probe (line 14) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

";

    /// Крейт без doctest: блок пуст, но стоит в журнале.
    const EMPTY: &str = "   Doc-tests demo

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

";

    fn log(parts: &[&str]) -> String {
        parts.concat()
    }

    fn refused(text: &str) -> String {
        passed_attacks(text).expect_err("журнал отвергнут")
    }

    #[test]
    fn only_attacks_are_counted_toward_the_floor() {
        // Обычный doctest чтения реестра пола атак не набирает (работа 46).
        assert!(!is_passed_attack(
            "test crates/dacc-core/src/nonempty.rs - nonempty::NonEmpty (line 12) ... ok"
        ));
        // Атакующий doctest — набирает.
        assert!(is_passed_attack(
            "test crates/dacc-knowledge/src/attacks.rs - attacks (line 11) - compile fail ... ok"
        ));
        for line in [
            "test attacks::e1 ... ok",
            "test crates/a.rs - x (line 3) ... FAILED",
            "test crates/a.rs - x (line three) - compile fail ... ok",
            "test result: ok. 20 passed; 0 failed",
        ] {
            assert!(!is_passed_attack(line), "{line}");
        }
    }

    /// Блок, где атака корня крейта (`//!` в lib.rs) стоит рядом с атакой
    /// элемента; rustdoc пишет корню пустое имя элемента.
    const ROOT_BLOCK: &str = "   Doc-tests probe

running 3 tests
test src/lib.rs - (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok
test src/lib.rs - (line 14) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

";

    #[test]
    fn a_crate_root_attack_without_an_item_name_is_an_attack() {
        // Работа w-crate-root-attacks: у doctest корня крейта пустой путь
        // элемента; прежний разбор требовал непустого имени и не считал его.
        assert!(is_passed_attack(
            "test src/lib.rs - (line 12) - compile fail ... ok"
        ));
        assert!(is_passed_attack(
            "test crates/dacc-core/src/lib.rs - (line 1) - compile fail ... ok"
        ));
        for line in [
            // Обычный пример корня пола не набирает.
            "test src/lib.rs - (line 12) ... ok",
            // Упавшая и пропущенная атаки не прошли.
            "test src/lib.rs - (line 12) - compile fail ... FAILED",
            "test src/lib.rs - (line 12) - compile fail ... ignored",
            // Без файла, без разделителя, без номера строки — не строка rustdoc.
            "test - (line 12) - compile fail ... ok",
            "test  - (line 12) - compile fail ... ok",
            "test src/lib.rs -(line 12) - compile fail ... ok",
            "test src/lib.rs - (line ) - compile fail ... ok",
            "test src/lib.rs - (line x) - compile fail ... ok",
            // Имя из одних пробелов — не имя и не пустой путь корня.
            "test src/lib.rs -   (line 12) - compile fail ... ok",
        ] {
            assert!(!is_passed_attack(line), "{line}");
        }
    }

    #[test]
    fn a_crate_root_attack_enters_the_tally_of_its_block() {
        assert_eq!(passed_attacks(&log(&[PREFIX, ROOT_BLOCK])), Ok(2));
    }

    #[test]
    fn the_integrity_checks_still_hold_for_a_block_with_a_root_attack() {
        let reason = refused(&log(&[PREFIX, ROOT_BLOCK, ROOT_BLOCK]));
        assert!(
            reason.contains("crate probe has a second block"),
            "{reason}"
        );
        let torn = ROOT_BLOCK.replace(
            "test src/lib.rs - (line 3) - compile fail ... ok\n",
            "est src/lib.rs - (line 3) - compile fail ... ok\n",
        );
        let reason = refused(&log(&[PREFIX, &torn]));
        assert!(reason.contains("says 3 tests"), "{reason}");
    }

    #[test]
    fn an_intact_log_counts_the_attacks_of_every_block() {
        assert_eq!(passed_attacks(&log(&[PREFIX, BLOCK, EMPTY])), Ok(2));
        assert_eq!(passed_attacks(PREFIX), Ok(0), "ни одного блока — ноль атак");
    }

    #[test]
    fn a_crate_block_written_twice_is_refused_not_added() {
        // Прежний счёт складывал оба блока: 4 вместо 2 на неизменном дереве.
        let reason = refused(&log(&[PREFIX, BLOCK, EMPTY, BLOCK]));
        assert!(
            reason.contains("crate probe has a second block"),
            "{reason}"
        );
    }

    #[test]
    fn the_tail_of_another_run_after_the_last_block_is_refused() {
        // Образ воспроизведения: оборванная строка, целая строка атаки и чужой
        // итог — след первого прогона за концом журнала второго.
        let tail = "ome (line 83) ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
";
        let reason = refused(&log(&[PREFIX, BLOCK, tail]));
        assert!(reason.contains("a test line after the result"), "{reason}");
        // Один чужой итог без строк атак тоже не остаётся незамеченным.
        let result = "test result: ok. 51 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s\n";
        let reason = refused(&log(&[PREFIX, BLOCK, result]));
        assert!(reason.contains("a second result line"), "{reason}");
        // Тот же итог перед первым блоком — вне любого блока.
        let reason = refused(&log(&[PREFIX, result, BLOCK]));
        assert!(reason.contains("outside any Doc-tests block"), "{reason}");
    }

    #[test]
    fn a_torn_line_inside_a_block_breaks_the_tally() {
        let torn = BLOCK.replace(
            "test src/lib.rs - probe (line 9) - compile fail ... ok\n",
            "est src/lib.rs - probe (line 9) - compile fail ... ok\n",
        );
        let reason = refused(&log(&[PREFIX, &torn]));
        assert!(reason.contains("says 3 tests"), "{reason}");
        assert!(reason.contains("the log shows 2"), "{reason}");
    }

    #[test]
    fn a_block_without_a_result_line_is_refused() {
        let cut = BLOCK.split("\ntest result:").next().expect("начало блока");
        let reason = refused(&log(&[PREFIX, cut, "\n", EMPTY]));
        assert!(reason.contains("has no result line"), "{reason}");
        let reason = refused(&log(&[PREFIX, cut]));
        assert!(reason.contains("has no result line"), "{reason}");
    }

    #[test]
    fn a_second_running_line_is_refused() {
        let doubled = BLOCK.replace("running 3 tests\n", "running 3 tests\nrunning 3 tests\n");
        let reason = refused(&log(&[PREFIX, &doubled]));
        assert!(reason.contains("a second `running` line"), "{reason}");
    }

    #[test]
    fn nul_bytes_of_a_sparse_log_are_refused() {
        let sparse = log(&[PREFIX, "\0\0\0\0", BLOCK]);
        assert!(refused(&sparse).contains("NUL bytes"));
    }

    #[test]
    fn ignored_and_single_tests_are_part_of_the_tally() {
        let block = "   Doc-tests probe

running 2 tests
test src/lib.rs - probe (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) ... ignored

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests solo

running 1 test
test src/lib.rs - solo (line 4) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
        assert_eq!(passed_attacks(block), Ok(2));
    }

    #[test]
    fn the_reason_is_not_an_invitation_to_raise_the_floor() {
        // `work done` поднимает точный пол по тексту «above the exact floor».
        let reason = refused(&log(&[BLOCK, BLOCK]));
        assert!(!reason.contains("above the exact floor"), "{reason}");
    }
}
