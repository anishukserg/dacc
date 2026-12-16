//! Что в изменении меры ослабляет правило (ADR-2026-061, решение 68).
//!
//! Храповик правил ослабляется параметром меры, и ручку называет сама мера: знание о том, какое
//! направление изменения параметра мягче, живёт рядом с параметром, а не в калитке. Калитка
//! печатает названные ручки и требует трейлер `Dacc-Loosen`. Ужесточение — пустой ответ.
//!
//! Общие правила параметров, одинаковые для каждой меры:
//!
//! - число: больше — мягче;
//! - флаг ограничения области (`production_only`): включённый — мягче;
//! - область: область правила — там, где оно действует, и ослабляет правило то, что оно видит
//!   меньше кода. Снятый включающий шаблон и добавленное исключение — уже, мягче (ручка
//!   `scope narrowed`); расширение — добавленный включающий шаблон, снятое исключение — строже
//!   и ничего не стоит. Шаблоны сравниваются по тексту, вложение языка шаблонов не вычисляется:
//!   область, у которой что-то сужено, а что-то расширено (переписанный шаблон), несравнима и
//!   мягче консервативно (ручка `scope changed`). Чтобы расширить область, добавляют шаблон,
//!   сохраняя прежние, а не переписывают их;
//! - шаблон: варианты через `|` (решение 70). Новый шаблон не мягче прежнего, только если
//!   выполнены оба условия. Первое, покрытие: для каждого прежнего варианта есть новый, являющийся
//!   его непрерывной частью (короче или тот же вариант строже или равен); снятый вариант, не
//!   покрытый другим, — ручка `pattern changed`, подробность называет его. Второе, захват: ни один
//!   вариант нового шаблона не может забрать вхождение у варианта прежнего. В позиции побеждает
//!   самый длинный вариант, вхождения не перекрываются, поэтому вариант нового, что строго
//!   содержит вариант прежнего (`unsafe {` и `; unsafe {`) или перекрывается с ним концом и
//!   началом (`a b` и `b c`, `a b` и `z a`, `a a b` и `a a`: конец длины `k` одного равен началу
//!   другого при `k` меньше длин обоих), забирает у него позицию: вхождений становится меньше,
//!   вхождение сдвигается, а у `MarkerNear` уносит с собой окно пометки. Сверяется каждая пара
//!   «вариант нового, вариант прежнего», кроме пар, где оба варианта есть и в прежнем, и в новом
//!   шаблоне: они соседствовали и прежде. Поэтому ручка — добавленный вариант, содержащий прежний
//!   или перекрывающийся с ним; вариант, что остался, но потерял соседа (`c c | a c` ->
//!   `c | c c`); сужение, что перекрывается с прежним (`a a b` -> `a a`, `a b a` -> `b a`),
//!   и у шаблона из одного варианта тоже. Подробность называет непокрытые прежние варианты и пары
//!   «вариант нового, вариант прежнего»; у шаблонов из одного варианта с обеих сторон, которые новый
//!   не покрывает, подробности нет. Свободны: добавленный вариант, не содержащий прежних и не
//!   перекрывающийся с ними (`.unwrap(` и `.expect(`, новый модуль правила), перестановка и
//!   обычное сужение до части прежнего без перекрытия концами (`std::env::var` -> `env::var`,
//!   `unsafe {` -> `unsafe`). Атом (строка в кавычках, `atom.rs`) сравнивается по тому, что он
//!   ловит. В покрытии новый атом ловит не меньше прежнего, если каждый литерал, пойманный прежним,
//!   пойман новым: при прежнем с `i` нужен новый с `i`; точный при точном — равные значения; по
//!   началу — значение нового есть начало значения прежнего (точного или по началу); точный при
//!   прежнем по началу — никогда; под свёрткой ASCII, если новый с `i`. Префикс вместо точного
//!   значения и форма без учёта регистра вместо учитывающей бесплатны, обратные замены — ручка. В
//!   захвате «равны» читается как «могут поймать один литерал» (`"a"*` и `"ab"`, `i"A"` и `"a"`):
//!   два разных атома могут совпасть, и добавленный вариант с таким атомом забирает позицию. Разрыв
//!   `..N` в покрытии покрывает только разрыв с тем же N: более длинный ловит не меньше, но забирает
//!   позицию (`a ..1 b` на `a x a b` даёт вхождение `a b`, а `a ..2 b` — всё `a x a b`, вхождение
//!   начинается раньше, и окно `MarkerNear` сдвигается), поэтому любое изменение N, вставка разрыва и
//!   снятие — ручка. В захвате у нового варианта с разрывом ответ всегда «может забрать» (разрыв
//!   проглатывает вхождение прежнего целиком, даже без общих токенов: `a` -> `a | x ..5 y` на
//!   `x a y`); если разрыв только у прежнего — когда какой-то элемент нового может совпасть с каким-то
//!   элементом прежнего (`a ..3 b` -> `a` покрыто, но стоит ручки); без разрывов отношение прежнее, а
//!   пары «оба варианта есть в обоих шаблонах» не судятся и тут. Подробность называет прежний и новый
//!   шаблон в каноническом виде, как у слов. Граница доказана перебором, а не выводом: 25 тысяч пар
//!   шаблонов на алфавит из слов `a b c` и из `a b`, а также из слова `a` и атомов `"x"`, `"xy"`,
//!   `"x"*`, `i"X"`, `i"X"*` и из одних атомов, по 8 текстов каждая (слова и литералы `"x"`, `"xy"`,
//!   `"X"`, `"y"`), ни одна пара без ручки не теряет и не сдвигает вхождение
//!   (`pattern_ratchet_property_tests.rs`). `production_only` в границу входит: на текстах с тестовым
//!   элементом посреди, где вариант может лечь через границу тестового кода, пара без ручки тоже не
//!   теряет и не сдвигает вхождение, а выбор вхождения сверен с эталоном. Разрывы `..1` и `..2` тоже
//!   в переборе: алфавиты со словами `a b`, со `;` и скобками (в текстах скобки парные, `;` где
//!   придётся) и с атомами, половина пар — правка прежнего шаблона, и на этих парах прежний текст
//!   решения «разрыв не короче прежнего ловит не меньше» теряет и сдвигает. Граница перебора: разрывы
//!   только размера 1 и 2, до трёх элементов в варианте, до девяти токенов в тексте; один большой
//!   разовый прогон (до четырёх элементов, разрывы 1–3, 12 токенов, 300 тысяч пар на алфавит) тоже
//!   ничего не нашёл, но в постоянный тест не входит. Шаблон, который не разобрать, строже не
//!   считается;
//! - вид меры сменился — мягче: параметры разных мер не сравниваются.
//!
//! Охват правила (`reach.rs`) сравнивается по тем же общим правилам: охват — там, где правило
//! действует, и мягче то, что видит меньше. Пустое значение значит «все», поэтому сужает и переход к
//! списку:
//!
//! - члены — шаблоны имён (`members.rs`: `*`, `?`, `!` первым знаком исключает); они сравниваются по
//!   тексту, как область, и смысл шаблона не вычисляется (решение 70). Снятый включающий и
//!   добавленное исключение — уже (ручка `members narrowed`, подробность называет элемент:
//!   `removed `x``, `added the exclusion `y``). Снятый и добавленный включающий вместе, то есть
//!   переписанный шаблон, и любое сужение вместе с расширением несравнимы: одна ручка
//!   `members changed`, `["engine-*"]` и `["engine-core", "engine-wal"]` — в обе стороны, и что
//!   они выбирают тех же членов, храповик не знает. Из пустого списка (все члены) в названные —
//!   уже, одна ручка, в том числе в `["*"]`: лишняя ручка допустима. Добавленный включающий, снятое
//!   исключение и пустой список вместо названных — шире, строже и ничего не стоят. Прежние имена без
//!   знаков: убранное имя — по-прежнему `members narrowed`, а замена одних имён другими — теперь
//!   `members changed`;
//! - область у мер без собственной области: те же ручки, что у области меры (`scope narrowed`,
//!   `scope changed`), а из пустой области (все файлы) в заданную — уже (одна ручка `scope narrowed`).
//!   Заданная область вместо пустой — шире и ничего не стоит. Область у мер с собственной областью —
//!   параметр меры, и её сравнивает мера;
//! - предел в байтах у `FileBytes` — число: больше — мягче;
//! - тестовые пути (`tests`): больше тестовых файлов — правило судит меньше производственного кода,
//!   то есть мягче; смотреть надо с другой стороны, чем на область. Добавленный шаблон (и переход от
//!   пустого поля к списку) — ручка `tests widened` на каждый шаблон; снятый шаблон и переход от
//!   списка к пустому полю — строже и ничего не стоят; снятый и добавленный вместе (переписанный
//!   шаблон) несравнимы — ручка `tests changed`, одна. Шаблоны сравниваются по тексту, язык
//!   шаблонов не сравнивается, и это то же сравнение, что у области (`scope_change`): включающие
//!   шаблоны, только добавленные, — шире.
//!
//! Только у `PatternInventory`: режим. Из `exact` в `ratchet-down` — мягче, потому что убыль
//! вхождений перестаёт быть ошибкой; обратный переход строже. Шаблон, область и флаг те же, что у
//! `ForbiddenPattern`. Закрепления лежат в `dacc.allow`, и их рост — прежняя ручка этого файла,
//! а не ручка меры: в режиме `exact` новое вхождение в инвентарь и есть рост числа.
//!
//! Только у `RequiredAttr`: атрибут. Направление его смены не доказывается — подчинения у атрибутов
//! нет (`attr.rs`), — поэтому любая смена токенов ослабляет; тот же атрибут в другой раскладке
//! пробелов не меняется. Запись известного долга корня — прежняя ручка `dacc.allow`.
//!
//! Только у `MarkerNear`:
//!
//! - окно: больше — мягче (пометка дальше от вхождения засчитывается);
//! - пометка: мягче любая смена, кроме одной, направление которой доказано. Пометка — подстрока
//!   текста комментария, поэтому новая пометка, содержащая прежнюю как подстроку, годится только
//!   комментариям, что годны и прежней, и строже или равна ей; строка пометки при этом та же, ведь
//!   в пометке нет перевода строки. Любая другая смена (другой текст, короче, другой регистр)
//!   сравнению не поддаётся и считается мягче.

use crate::build_scripts;
use crate::edges;
use crate::glob::{missing_from, scope_change, ScopeChange};
use crate::inventory::Mode;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;
use crate::project::Rule;

/// Одна ослабленная ручка параметра меры.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loosening {
    /// Название ручки: `limit raised`, `scope narrowed`, …
    pub knob: &'static str,
    /// Что именно изменилось, коротко: `limit 500 -> 600`.
    pub detail: String,
}

fn knob(knob: &'static str, detail: String) -> Loosening {
    Loosening { knob, detail }
}

/// Рост числового параметра.
fn raised(name: &str, old: usize, new: usize) -> Option<Loosening> {
    (new > old).then(|| knob("limit raised", format!("{name} {old} -> {new}")))
}

/// Шаблон лексем изменён на тот, что ловит меньше (общее правило мер с шаблоном): какой-то прежний
/// вариант не ловится новым либо вариант нового шаблона может забрать вхождение у варианта прежнего.
/// Подробность называет непокрытые прежние варианты (у прежнего шаблона с несколькими вариантами) и
/// пары «вариант нового, вариант прежнего». У шаблонов из одного варианта с обеих сторон, которые
/// новый не покрывает, подробности нет: сообщение прежнее.
pub(crate) fn pattern_knob(old: &str, new: &str) -> Option<Loosening> {
    let head = format!("`{}` -> `{}`", shown(old), shown(new));
    let detail = match (Pattern::parse(old), Pattern::parse(new)) {
        (Ok(old), Ok(new)) => {
            let takers = old.position_takers(&new);
            let covered = new.is_part_of(&old);
            if covered && takers.is_empty() {
                return None;
            }
            let single = !old.has_alternatives() && !new.has_alternatives();
            let mut notes = Vec::new();
            if old.has_alternatives() {
                let named: Vec<String> = old
                    .uncovered_by(&new)
                    .iter()
                    .map(|variant| format!("`{}`", variant.display()))
                    .collect();
                if !named.is_empty() {
                    notes.push(format!(
                        "not caught by the new pattern: {}",
                        named.join(", ")
                    ));
                }
            }
            if covered || !single {
                for (taker, taken) in takers {
                    notes.push(format!(
                        "alternative `{}` can take the position of `{}`",
                        taker.display(),
                        taken.display()
                    ));
                }
            }
            if notes.is_empty() {
                head
            } else {
                format!("{head}; {}", notes.join("; "))
            }
        }
        // Шаблон, который не разобрать, строже не считается.
        _ => head,
    };
    Some(knob("pattern changed", detail))
}

/// Имена ручек списка с включающими и исключающими элементами: сужение и несравнимое изменение.
type ListKnobs = (&'static str, &'static str);

const SCOPE_KNOBS: ListKnobs = ("scope narrowed", "scope changed");
const MEMBERS_KNOBS: ListKnobs = ("members narrowed", "members changed");

/// Список из включающих и исключающих элементов — область правила или его члены — там, где правило
/// действует, и мягче то, что видит меньше. Сужение (снятый включающий элемент, добавленное
/// исключение) — по ручке `narrowed` на каждое; список, у которого одно сужено, а другое расширено
/// (переписанный шаблон), несравним и ослабляет одной ручкой `changed`. Расширение — ужесточение,
/// пустой ответ. Элементы сравниваются по тексту (`scope_change`).
fn text_knobs(old: &[String], new: &[String], (narrowed, changed): ListKnobs) -> Vec<Loosening> {
    match scope_change(old, new) {
        ScopeChange::NotNarrower => Vec::new(),
        ScopeChange::Narrower(details) => details
            .into_iter()
            .map(|detail| knob(narrowed, detail))
            .collect(),
        ScopeChange::Incomparable(details) => {
            vec![knob(changed, details.join(", "))]
        }
    }
}

/// Область меры с собственной областью.
fn scope_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    text_knobs(old, new, SCOPE_KNOBS)
}

/// `production_only` из false в true: тестовый код выпал из проверки.
fn production_only_knob(old: bool, new: bool) -> Option<Loosening> {
    (!old && new).then(|| knob("production_only enabled", "false -> true".to_owned()))
}

/// Ручки шаблона, области и `production_only` вместе, в порядке параметров: общая часть
/// `ForbiddenPattern` и `PatternInventory`, которые ловят одни и те же вхождения.
fn pattern_scope_knobs(
    old: (&str, &[String], bool),
    new: (&str, &[String], bool),
) -> Vec<Loosening> {
    let mut out: Vec<Loosening> = pattern_knob(old.0, new.0).into_iter().collect();
    out.extend(scope_knobs(old.1, new.1));
    out.extend(production_only_knob(old.2, new.2));
    out
}

/// Ручки мер с шаблоном: `ForbiddenPattern`, `PatternInventory` и `MarkerNear`. `None` — пара мер
/// не из этих видов.
fn pattern_measure_knobs(old: &MeasureBuf, new: &MeasureBuf) -> Option<Vec<Loosening>> {
    Some(match (old, new) {
        (
            MeasureOf::ForbiddenPattern {
                pattern,
                scope,
                production_only,
            },
            MeasureOf::ForbiddenPattern {
                pattern: new_pattern,
                scope: new_scope,
                production_only: new_production_only,
            },
        ) => pattern_scope_knobs(
            (pattern, scope, *production_only),
            (new_pattern, new_scope, *new_production_only),
        ),
        (
            MeasureOf::PatternInventory {
                pattern,
                scope,
                production_only,
                mode,
            },
            MeasureOf::PatternInventory {
                pattern: new_pattern,
                scope: new_scope,
                production_only: new_production_only,
                mode: new_mode,
            },
        ) => {
            let mut out = pattern_scope_knobs(
                (pattern, scope, *production_only),
                (new_pattern, new_scope, *new_production_only),
            );
            out.extend(mode_knob(mode, new_mode));
            out
        }
        (
            MeasureOf::MarkerNear {
                pattern,
                marker,
                window,
                scope,
                production_only,
            },
            MeasureOf::MarkerNear {
                pattern: new_pattern,
                marker: new_marker,
                window: new_window,
                scope: new_scope,
                production_only: new_production_only,
            },
        ) => marker_near_knobs(
            (pattern, marker, *window, scope, *production_only),
            (
                new_pattern,
                new_marker,
                *new_window,
                new_scope,
                *new_production_only,
            ),
        ),
        _ => return None,
    })
}

/// Ручки `MarkerNear` вместе, в порядке параметров: шаблон, пометка, окно, область и
/// `production_only`.
fn marker_near_knobs(
    old: (&str, &str, usize, &[String], bool),
    new: (&str, &str, usize, &[String], bool),
) -> Vec<Loosening> {
    let (pattern, marker, window, scope, production_only) = old;
    let (new_pattern, new_marker, new_window, new_scope, new_production_only) = new;
    let mut out: Vec<Loosening> = pattern_knob(pattern, new_pattern).into_iter().collect();
    out.extend(marker_knob(marker, new_marker));
    out.extend(
        (new_window > window)
            .then(|| knob("window widened", format!("window {window} -> {new_window}"))),
    );
    out.extend(scope_knobs(scope, new_scope));
    out.extend(production_only_knob(production_only, new_production_only));
    out
}

/// Режим инвентаря изменён на более мягкий: из `exact` в `ratchet-down` убыль вхождений перестаёт
/// быть ошибкой. Обратный переход строже. Режим, который не разобрать, сравнению не поддаётся, и
/// его смена считается мягче.
fn mode_knob(old: &str, new: &str) -> Option<Loosening> {
    let relaxed = match (Mode::parse(old), Mode::parse(new)) {
        (Ok(old), Ok(new)) => old == Mode::Exact && new == Mode::RatchetDown,
        _ => old != new,
    };
    relaxed.then(|| knob("mode relaxed", format!("`{old}` -> `{new}`")))
}

/// Пометка изменена на ту, что не является расширением прежней: новая, содержащая прежнюю
/// подстрокой, принимает подмножество принимаемого прежней (см. описание выше).
fn marker_knob(old: &str, new: &str) -> Option<Loosening> {
    (!new.contains(old)).then(|| knob("marker changed", format!("`{old}` -> `{new}`")))
}

/// Атрибут изменён: токены другие. Подчинения у атрибутов нет, поэтому направление не доказать,
/// и любая смена — ослабление; та же последовательность токенов в другой раскладке — нет.
fn attr_knob(old: &str, new: &str) -> Option<Loosening> {
    let same = matches!(
        (Pattern::parse_single(old, "attribute"), Pattern::parse_single(new, "attribute")),
        (Ok(old), Ok(new)) if old == new
    );
    (!same).then(|| {
        knob(
            "attr changed",
            format!("`{}` -> `{}`", shown(old), shown(new)),
        )
    })
}

impl MeasureBuf {
    /// Ручки, которые изменение этой меры в `newer` ослабляет; пусто — `newer` не мягче. Меры
    /// сравниваются как две версии одного правила: вид меры, сменившийся целиком, — одна ручка.
    #[must_use]
    pub fn loosened_by(&self, newer: &MeasureBuf) -> Vec<Loosening> {
        if self == newer {
            return Vec::new();
        }
        if let Some(knobs) = pattern_measure_knobs(self, newer) {
            return knobs;
        }
        match (self, newer) {
            (
                MeasureOf::FileLines { limit, test_limit },
                MeasureOf::FileLines {
                    limit: new_limit,
                    test_limit: new_test_limit,
                },
            ) => [
                raised("limit", *limit, *new_limit),
                raised("test_limit", *test_limit, *new_test_limit),
            ]
            .into_iter()
            .flatten()
            .collect(),
            (MeasureOf::PubModCount { max }, MeasureOf::PubModCount { max: new_max }) => {
                raised("max", *max, *new_max).into_iter().collect()
            }
            (MeasureOf::FileBytes { limit }, MeasureOf::FileBytes { limit: new_limit }) => {
                raised("limit", *limit, *new_limit).into_iter().collect()
            }
            (
                MeasureOf::BannedEdges {
                    from, to, kinds, ..
                },
                MeasureOf::BannedEdges {
                    from: new_from,
                    to: new_to,
                    kinds: new_kinds,
                    ..
                },
            ) => edges::loosenings((from, to, kinds), (new_from, new_to, new_kinds)),
            (
                MeasureOf::BuildScripts { allowed },
                MeasureOf::BuildScripts {
                    allowed: new_allowed,
                },
            ) => build_scripts::widened(allowed, new_allowed),
            (MeasureOf::Acyclic { kinds }, MeasureOf::Acyclic { kinds: new_kinds }) => {
                edges::narrowed(kinds, new_kinds).into_iter().collect()
            }
            (MeasureOf::RequiredAttr { attr }, MeasureOf::RequiredAttr { attr: new_attr }) => {
                attr_knob(attr, new_attr).into_iter().collect()
            }
            // Меры без параметров равны сами себе (отсёк `==` выше), а разные виды не сравниваются.
            (old, new) => vec![knob(
                "measure changed",
                format!("{} -> {}", old.kind(), new.kind()),
            )],
        }
    }
}

/// Имена или шаблоны в обратных кавычках через запятую.
fn listed(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    quoted.join(", ")
}

/// Охват-список (члены или область у меры без собственной области): пустой список — «все», и из
/// него в заданный — уже, одна ручка `narrowed` (в том числе в `*`: текст не доказывает, что шаблон
/// выбирает всех). Заданный список вместо пустого — шире, пустой ответ. Два заданных сравнивает
/// `text_knobs`: по тексту, без вычисления вложения шаблонов.
fn reach_knobs(old: &[String], new: &[String], every: &str, knobs: ListKnobs) -> Vec<Loosening> {
    match (old.is_empty(), new.is_empty()) {
        (_, true) => Vec::new(),
        (true, false) => vec![knob(knobs.0, format!("every {every} -> {}", listed(new)))],
        (false, false) => text_knobs(old, new, knobs),
    }
}

/// Тестовые пути правила: больше тестовых файлов — правило судит меньше производственного кода,
/// то есть мягче. Сравнение то же, что у области, с обратным смыслом: у области шире — строже, у
/// тестовых путей — мягче. Добавленные шаблоны при прежних — по ручке `tests widened` на каждый;
/// снятые — строже, пустой ответ; снятый вместе с добавленным (переписанный шаблон) несравним и
/// ослабляет одной ручкой `tests changed`. Поле без исключений: `!` в нём отказ проверки правила.
fn tests_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    match scope_change(old, new) {
        ScopeChange::NotNarrower => missing_from(new, old, "added")
            .into_iter()
            .map(|detail| knob("tests widened", detail))
            .collect(),
        ScopeChange::Narrower(_) => Vec::new(),
        ScopeChange::Incomparable(details) => {
            vec![knob("tests changed", details.join(", "))]
        }
    }
}

impl Rule {
    /// Ручки, которые изменение этого правила в `newer` ослабляет: ручки меры, затем члены, затем
    /// область охвата, затем тестовые пути. Пусто — `newer` не мягче.
    #[must_use]
    pub fn loosened_by(&self, newer: &Rule) -> Vec<Loosening> {
        let mut out = self.measure.loosened_by(&newer.measure);
        out.extend(reach_knobs(
            &self.members,
            &newer.members,
            "member",
            MEMBERS_KNOBS,
        ));
        out.extend(reach_knobs(&self.scope, &newer.scope, "file", SCOPE_KNOBS));
        out.extend(tests_knobs(&self.tests, &newer.tests));
        out
    }
}

/// Шаблон в каноническом виде для сообщения; не разбираемый показывается как есть.
fn shown(pattern: &str) -> String {
    Pattern::parse(pattern).map_or_else(|_| pattern.to_owned(), |p| p.display())
}
