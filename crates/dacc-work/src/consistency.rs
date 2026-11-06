//! Сверки записей между собой (решения 35, 65 и работа w-land-atomic-discharge):
//! `const`-функции, из которых скан порождает утверждения реестра. Нарушение —
//! ошибка вычисления константы, а не находка валидатора. Схема записей — в
//! [`crate::schema`].

use crate::optional::LimitationStatus;
use crate::schema::{
    slug_eq, Discharge, Limitation, Obligation, Slice, WorkItem, WorkOrigin, WorkState,
};
use dacc_core::{BlastRadius, WorkRef};

/// Радиус работы не выше потолка её среза.
///
/// Функция `const`: скан порождает утверждение на каждую единицу работы,
/// и нарушение становится ошибкой вычисления константы, а не находкой
/// валидатора. Правило связывает две записи, но вычисляется компилятором.
pub const fn radius_within_slice(work: &WorkItem, slices: &[&Slice]) -> bool {
    let mut i = 0;
    while i < slices.len() {
        if slug_eq(slices[i].id, work.slice.as_str()) {
            return work.radius as u8 <= slices[i].max_radius as u8;
        }
        i += 1;
    }
    false
}

/// Работа с происхождением `Toil` не может объявить радиус выше `Local`:
/// рутина не трогает публичный API крейта. Функция `const`: скан порождает
/// утверждение на каждую единицу работы, и нарушение становится ошибкой
/// вычисления константы, а не находкой валидатора. Сверка не знает состояний работы и судит
/// каждую Toil выше Local: `emit_registry` порождает [`toil_radius_settled`], а эту зовёт
/// `build.rs`, собранный из отдельных функций.
pub const fn toil_within_local_radius(work: &WorkItem) -> bool {
    if let WorkOrigin::Toil { .. } = work.origin {
        return matches!(work.radius, BlastRadius::Local);
    }
    true
}

/// Норма «рутина не выше Local» судит работу, которая ещё не посажена (дефект, работа
/// w-toil-landed-radius). Норма появилась позже, чем были посажены работы, и направляет новую
/// работу, а прошлого не меняет: посаженная запись Toil с радиусом выше Local — история, и проект
/// не обязан переписывать её, чтобы реестр собрался (решение 76: выпуск не заставляет проект
/// переписывать историю). Правило нарушает работа Toil выше Local в состоянии `Planned` или
/// `Started`; `Landed`, `LandedFromHistory` и `Abandoned` — состояния, после которых событий у
/// работы нет ([`WorkState::is_finished`]), и норма их не судит. Работа не Toil и работа с
/// радиусом Local проходят в любом состоянии.
///
/// Работа, которой нет в свёртке `states`, не посажена: это расхождение с файлом, а не история, и
/// Toil выше Local в таком случае судится (поиск закрыт, как у `not_abandoned`).
///
/// Посадка работы Toil выше Local отказывает, как и раньше: калитка собирает реестр на дереве
/// будущего коммита, где событий приземления самой работы ещё нет, и её состояние там `Planned`
/// или `Started`. Функция `const`: скан порождает утверждение на каждую единицу работы, и
/// нарушение — ошибка вычисления константы. [`toil_within_local_radius`] остаётся прежним, без
/// состояний: его может звать `build.rs`, собранный из отдельных функций.
pub const fn toil_radius_settled(work: &WorkItem, states: &[(WorkRef, WorkState)]) -> bool {
    toil_within_local_radius(work) || finished(work.id, states)
}

/// После состояния работы событий у неё нет: посажена, посажена из истории или снята. Работа,
/// которой нет в свёртке, не завершена.
const fn finished(id: &str, states: &[(WorkRef, WorkState)]) -> bool {
    let mut k = 0;
    while k < states.len() {
        if slug_eq(id, states[k].0.as_str()) {
            return states[k].1.is_finished();
        }
        k += 1;
    }
    false
}

/// Каждое обязательство погашено работой, которая не брошена — приземлённой,
/// начатой или запланированной (решение 35, работа w-land-atomic-discharge).
/// Функция `const`: скан порождает утверждение, и нарушение — ошибка вычисления
/// константы, а не находка валидатора. Так молчаливое забывание обязательства
/// невыразимо.
pub const fn obligations_redeemed(
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < obligations.len() {
        if !redeemed(obligations[i], work, states) {
            return false;
        }
        i += 1;
    }
    true
}

const fn redeemed(
    obligation: &Obligation,
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut j = 0;
    while j < work.len() {
        if origin_discharges(obligation.discharge, obligation.id, work[j].origin)
            && not_abandoned(work[j].id, states)
        {
            return true;
        }
        j += 1;
    }
    false
}

/// Совпадает ли происхождение работы с условием погашения обязательства.
const fn origin_discharges(discharge: Discharge, id: &str, origin: WorkOrigin) -> bool {
    match discharge {
        Discharge::ByObligation => matches!(
            origin,
            WorkOrigin::Obligation(reference) if slug_eq(id, reference.as_str())
        ),
        Discharge::ByDecision(adr) => matches!(
            origin,
            WorkOrigin::Decision(reference) if slug_eq(adr.as_str(), reference.as_str())
        ),
        Discharge::BySpecification(rfc) => matches!(
            origin,
            WorkOrigin::Specification(reference) if slug_eq(rfc.as_str(), reference.as_str())
        ),
    }
}

/// Работа не брошена: запланирована, начата или приземлена. Приземление не
/// требуется заранее (курица и яйцо), но брошенная работа обязательство не
/// погашает. Поиск закрыт: свёртка даёт состояние каждой работы плана (и
/// `Planned`), а неизвестный идентификатор — расхождение с файлом — не исполнитель.
pub(crate) const fn not_abandoned(id: &str, states: &[(WorkRef, WorkState)]) -> bool {
    let mut k = 0;
    while k < states.len() {
        if slug_eq(id, states[k].0.as_str()) {
            return !matches!(states[k].1, WorkState::Abandoned);
        }
        k += 1;
    }
    false
}

/// Обратная сверка обязательств (работа w-obligation-gate-both-ways): каждое
/// решение или спецификация с маркером нормы `introduces_norm: true` имеет
/// исполнителя — не брошенную работу с происхождением Decision/Specification —
/// или записанное обязательство с предикатом [`Discharge`], ссылающимся на
/// него. Функция `const`: скан порождает утверждение, и норма без исполнителя
/// не может быть молча пропущена.
pub const fn norms_reconciled(
    adrs: &[(&str, bool)],
    rfcs: &[(&str, bool)],
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < adrs.len() {
        if adrs[i].1 && !norm_has_executor(adrs[i].0, false, obligations, work, states) {
            return false;
        }
        i += 1;
    }
    let mut j = 0;
    while j < rfcs.len() {
        if rfcs[j].1 && !norm_has_executor(rfcs[j].0, true, obligations, work, states) {
            return false;
        }
        j += 1;
    }
    true
}

/// Есть ли у нормы исполнитель: приземлённая работа или записанное обязательство.
const fn norm_has_executor(
    slug: &str,
    is_spec: bool,
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < work.len() {
        let matches = if is_spec {
            matches!(work[i].origin, WorkOrigin::Specification(r) if slug_eq(slug, r.as_str()))
        } else {
            matches!(work[i].origin, WorkOrigin::Decision(r) if slug_eq(slug, r.as_str()))
        };
        if matches && not_abandoned(work[i].id, states) {
            return true;
        }
        i += 1;
    }
    let mut k = 0;
    while k < obligations.len() {
        let matches = if is_spec {
            matches!(obligations[k].discharge, Discharge::BySpecification(r) if slug_eq(slug, r.as_str()))
        } else {
            matches!(obligations[k].discharge, Discharge::ByDecision(r) if slug_eq(slug, r.as_str()))
        };
        if matches {
            return true;
        }
        k += 1;
    }
    false
}

/// Каждое живое ограничение объявлено работой с происхождением
/// [`WorkOrigin::Divergence`], ссылающейся на него путём; принятое и снятое
/// работа не обязана объявлять (ADR-2026-078), а что принятому не мешает живая
/// работа, судит [`accepted_limitation_unclaimed`]. Функция `const`: скан
/// порождает утверждение, и необъявленное живое ограничение — ошибка
/// вычисления константы, а не находка валидатора.
pub const fn limitations_declared(limitations: &[&Limitation], work: &[&WorkItem]) -> bool {
    let mut i = 0;
    while i < limitations.len() {
        if matches!(limitations[i].optional.status, LimitationStatus::Live)
            && !declared(limitations[i].id, work)
        {
            return false;
        }
        i += 1;
    }
    true
}

/// Принятое ограничение не объявлено живой работой Divergence: у записи одно состояние — принята
/// с причиной или объявлена работой, — и не снятая работа, ссылающаяся на принятое ограничение,
/// второе состояние той же записи (ADR-2026-077, статус — ADR-2026-078). Снятая работа принятию
/// не мешает: записи снятой работы из реестра не убрать, пока журнал её называет, а естественный
/// путь проекта — решили не чинить, сняли заглушку, приняли ограничение. Состояние работы
/// берётся из свёртки журнала ([`WorkState`]), как у [`obligations_redeemed`]. Живое и снятое
/// ограничение сверка не касается. Функция `const`: скан порождает утверждение на каждое
/// ограничение, называющее его slug, и нарушение — ошибка вычисления константы.
pub const fn accepted_limitation_unclaimed(
    limitation: &Limitation,
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    if !matches!(limitation.optional.status, LimitationStatus::Accepted(_)) {
        return true;
    }
    let mut j = 0;
    while j < work.len() {
        if let WorkOrigin::Divergence {
            limitation: claimed,
            ..
        } = work[j].origin
        {
            if slug_eq(limitation.id, claimed.as_str()) && not_abandoned(work[j].id, states) {
                return false;
            }
        }
        j += 1;
    }
    true
}

const fn declared(slug: &str, work: &[&WorkItem]) -> bool {
    let mut j = 0;
    while j < work.len() {
        if let WorkOrigin::Divergence { limitation, .. } = work[j].origin {
            if slug_eq(slug, limitation.as_str()) {
                return true;
            }
        }
        j += 1;
    }
    false
}

#[cfg(test)]
#[path = "consistency_tests.rs"]
mod tests;
