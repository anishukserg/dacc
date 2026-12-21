//! Приземление работы: проверки коммита, доказательства, полный ярус калитки.

use crate::code;
use crate::land_independence::{self, Author};
use crate::message_rules::work_line;
use crate::work::{message, refused, short, stage_text, usage, work_number, Refusal};
use crate::work_context::{Context, Record};
use crate::{config, gate, git, hooks, layout, proof};
use dacc_journal::{time, Event, Evidence, GateVerdict, Kind, Proof, Stage, Subject};

pub(crate) fn land(id: &str, flags: &[&str], trailers: &[String]) -> Result<u8, Refusal> {
    let mut revision = "HEAD".to_owned();
    let mut proofs: Vec<Proof> = Vec::new();
    let mut words = flags.iter();
    while let Some(&flag) = words.next() {
        let value = words
            .next()
            .copied()
            .ok_or_else(|| usage(code::FLAG_NEEDS_VALUE, format!("{flag} needs a value")))?;
        match flag {
            "--commit" => value.clone_into(&mut revision),
            "--red-before" | "--mutation-proof" | "--anti-vacuum" => {
                proof_flag(&mut proofs, flag, value)?;
            }
            other => {
                return Err(usage(
                    code::UNKNOWN_ARGUMENT,
                    format!("unknown argument {other}"),
                ))
            }
        }
    }
    let context = Context::open_for_write()?;
    let number = work_number(id)?;
    let work = context.own_work(id)?;
    let stage = ensure_landable(&context, id, &number, &work)?;
    let root = &context.repo.root;
    let object = format!("{revision}^{{commit}}");
    let commit =
        git::read(root, &["rev-parse", "--verify", "--quiet", &object]).ok_or_else(|| {
            refused(
                code::REVISION_NOT_COMMIT,
                format!("revision {revision} is not a commit"),
            )
        })?;
    crate::land_rights::commit_belongs(root, id, &commit, &["HEAD"])?;
    let trailer = work_line(id);
    // Права профиля (w-landing-right-enforced, w-loosen-right): приземление и,
    // для коммита, ослабляющего храповик, право loosen. Проверка стоит до
    // красных прогонов: профиль без права не тратит на них время.
    let landing = crate::land_rights::check(&context.repo, id, &commit)?;
    // Независимость проверки по радиусу (w-land-independence, ADR-2026-066).
    let author = Author::of(&context.journal, &number, stage);
    land_independence::check(&context.repo, id, &commit, &landing.executor, &author)?;
    resolve_proofs(&context.repo, id, &work, &commit, &mut proofs)?;
    let journal = context.repo.config.journal_dir();
    let tree = proof::content_hash(root, &journal, &commit).ok_or_else(|| {
        usage(
            code::TREE_NOT_READ,
            format!("the tree of commit {} cannot be read", short(&commit)),
        )
    })?;
    let mut passed = Passed::pending(tree.clone(), &commit, proofs);
    let rehearsed = rehearsal(&work, &number, stage, &passed, &landing);
    let (gate_verdict, prose) =
        full_gate_run(&context.repo, &commit, rehearsed).map_err(|problem| {
            refused(
                code::FULL_TIER_FAILED,
                format!(
                    "the full gate tier did not pass on commit {}: {problem}",
                    short(&commit)
                ),
            )
        })?;
    // Доказательство полного яруса для этого дерева, как у `work done`: коммит
    // приземления меняет только журнал, и его хук проверит только журнал. Без
    // него коммит записей, прошедший ярус записей, оставил бы только
    // доказательство яруса записей, которого приземление не принимает, и хук
    // гонял бы ярус коммита второй раз (ADR-2026-077).
    if let Err(error) = proof::record(
        &context.repo.common_dir,
        &tree,
        &prose,
        Some(&gate_verdict.json()),
    ) {
        eprintln!("work land: proof not written: {error}");
    }
    passed.verdict = structured(&gate_verdict);
    let area = work.area(id)?;
    let events = landing_events(&number, stage, passed, &landing);
    let message = message(
        &config::fill(&context.repo.config.subject_landed, area, id),
        &format!("{}\nCommit {}.", work.title, short(&commit)),
        &trailer,
        trailers,
    );
    let code = crate::claims::record(&context.repo, id, events, &message)?;
    if code == 0 {
        crate::outcome::data(
            "landed",
            format!(
                "{{\"work\":{},\"commit\":{}}}",
                crate::format::string(id),
                crate::format::string(&commit)
            ),
        );
    }
    Ok(code)
}

/// События посадки для суда полной калитки (работа w-divergence-landing): те же, что запишет
/// посадка (одна функция [`landing_events`]), с заглушкой вместо вердикта, которого ещё нет;
/// окончательные события с настоящим вердиктом строятся после калитки.
///
/// Только для работы с происхождением Divergence или Defect: храповик ограничений (ADR-2026-078)
/// судит запись `Resolved(w)` по состоянию такой работы, и запись, которую снимает сама посадка,
/// в дереве без неё не сойдётся. Прочие нормы «работа ещё не приземлена» калитка судит по дереву
/// без посадки, как прежде: Toil выше Local приземлением не проходит
/// (`toil_radius_settled`, работа w-toil-landed-radius).
///
/// Пределы накладки. Её видят сверка «только дописывается», сверка не-`self` приземления с коммитом
/// (путь `work land`) и сборка реестра. Права, независимость, пометку начального приземления,
/// исполнителя и восстановление из истории шаги калитки судят по коммитам диапазона `c^..c` в git,
/// а не по дереву: накладки они не видят, и итоговые события судит хук коммита посадки. В накладку
/// не входит событие `closed` среза, которое `work done` дописывает под локом (`autoclose`):
/// реестр утверждает о закрытом срезе только «нет незавершённых работ», итог с `closed` сворачивает
/// хук. Стадия работы берётся из журнала рабочего дерева: `work land --commit <старый коммит>`
/// работы, чьё `started` записано позже этого коммита, накладывает gate и landed без started на
/// журнал, где работа ещё запланирована, и калитка отказывает.
pub(crate) fn rehearsal(
    work: &Record,
    number: &str,
    stage: Stage,
    passed: &Passed<'_>,
    landing: &crate::land_rights::Landing,
) -> Vec<Event> {
    if !work.defect {
        return Vec::new();
    }
    landing_events(number, stage, passed.clone(), landing)
}

/// Полный ярус закрытия работы (решение 33): выгружает дерево коммита и
/// исполняет `gate --full` — ярус коммита плюс MSRV и зависимости. Вердикт
/// калитки и его проза: приземление сохраняет их как доказательство для хэша
/// дерева. Вердикт обязательно с `msrv`: ярус коммита работу не приземляет.
/// Предварительные события посадки `rehearsal` накладываются на журнал
/// выгруженного дерева: калитка судит журнал, каким он станет после посадки,
/// и реестр дерева видит работу приземлённой, а её ограничение — снятым. Накладка
/// живёт только в каталоге калитки.
pub(crate) fn full_gate_run(
    repo: &git::Repo,
    commit: &str,
    rehearsal: Vec<Event>,
) -> Result<(gate::Verdict, String), String> {
    // Замок выгрузки — от стирания каталога до конца калитки (работа
    // w-gate-export-lock): параллельное приземление в этом каталоге git не
    // подменит файлы, на которых идут шаги. Замок сборки берёт сама калитка.
    let export = gate::ExportLock::acquire(repo)?;
    let tree = repo.git_dir.join(layout::COMMIT_TREE_DIR).join("land");
    hooks::export_commit(repo, commit, &tree, &export)?;
    crate::work_journal::overlay(&tree, &repo.config, rehearsal)?;
    let args = gate::land_args(&repo.root, commit, &tree);
    let (code, prose, structured) = gate::run_for_proof(&args, false);
    drop(export);
    if code != 0 {
        return Err(prose);
    }
    let verdict = structured.ok_or_else(|| "the gate returned no structured verdict".to_owned())?;
    if verdict.msrv.is_none() {
        return Err("the gate ran the commit tier, not the full tier — no msrv".to_owned());
    }
    Ok((verdict, prose))
}

/// Вердикт полного яруса в виде события gate.
pub(crate) fn structured(verdict: &gate::Verdict) -> GateVerdict {
    GateVerdict::Structured {
        passed: verdict.passed,
        total: verdict.total,
        skipped: verdict.skipped.clone(),
        attacks: verdict.attacks.unwrap_or(0),
        msrv: verdict.msrv.clone(),
    }
}

/// Разбор одного флага вида доказательства: предмет непустой, вид назван один раз.
pub(crate) fn proof_flag(proofs: &mut Vec<Proof>, flag: &str, value: &str) -> Result<(), Refusal> {
    let build: fn(String) -> Proof = match flag {
        "--red-before" => Proof::RedBefore,
        "--mutation-proof" => Proof::Mutation,
        _ => Proof::AntiVacuum,
    };
    let subject = value.trim().to_owned();
    if subject.is_empty() {
        return Err(usage(
            code::PROOF_SUBJECT_REQUIRED,
            format!("{flag} needs a non-empty subject"),
        ));
    }
    let kind = build(subject.clone()).key();
    if proofs.iter().any(|proof| proof.key() == kind) {
        return Err(usage(
            code::PROOF_REPEATED,
            format!("{flag} is stated once"),
        ));
    }
    proofs.push(build(subject));
    Ok(())
}

/// Работа ещё не завершена и её срез открыт; возвращает стадию работы.
pub(crate) fn ensure_landable(
    context: &Context,
    id: &str,
    number: &str,
    work: &Record,
) -> Result<Stage, Refusal> {
    let stage = context.journal.stage(number);
    if stage.is_finished() {
        return Err(refused(
            code::WORK_STAGE,
            format!("work {id} is already {}", stage_text(stage)),
        ));
    }
    if let Some(slice) = &work.slice {
        if let Some(file) = context.journal.closed_slices.get(slice) {
            return Err(refused(
                code::SLICE_ALREADY_CLOSED,
                format!("slice {slice} of work {id} is closed by event {file}"),
            ));
        }
    }
    Ok(stage)
}

/// Доказательства RedBefore приземления `commit`: общий путь `work land` и
/// `work done`. Гарантия «тест падал до починки» (работа w-evidence-land):
/// дефект — происхождение Defect — или необратимое изменение не приземляются
/// без вида RedBefore. Названные тесты исполняются на родителе (работы
/// w-red-before-exists, w-red-before-test и w-red-before-runs: тест с точным
/// именем и атрибутом, тестовые файлы коммита наложены на родителя, он обязан
/// не пройти там). Если `--red-before` не назван, доказательство ищется само
/// (работа w-executor-config, ADR-2026-063): красные на родителе тесты коммита.
/// Откуда снимается доказательство, решает [`crate::red_range::plan`] (ADR-2026-079):
/// с одного коммита, когда вне каталога реестра меняет файлы один, иначе по всем
/// коммитам работы; красный прогон на родителе. Зелёная половина одна для обоих путей
/// (`crate::red_range::green`): когда доказательство снято не с приземляемого
/// коммита, тест обязан существовать в дереве приземления, исполниться и пройти там;
/// снятое с самого приземляемого коммита — его тест в диффе, и общий ярус калитки
/// исполняет его.
pub(crate) fn resolve_proofs(
    repo: &git::Repo,
    id: &str,
    work: &Record,
    commit: &str,
    proofs: &mut Vec<Proof>,
) -> Result<(), Refusal> {
    let needs_red_before =
        work.defect || matches!(work.radius.as_deref(), Some("persistent" | "irreversible"));
    let named = proofs
        .iter()
        .any(|proof| matches!(proof, Proof::RedBefore(_)));
    let plan = crate::red_range::plan(repo, commit, id);
    if named || needs_red_before {
        if let Some(note) = plan.note() {
            println!("{note}");
        }
    }
    for proof in proofs.iter() {
        if let Proof::RedBefore(subject) = proof {
            plan.proves(repo, subject)
                .map_err(|(reason, text)| refused(reason, text))?;
        }
    }
    if needs_red_before && !named {
        let found = plan
            .detect(repo, id)
            .map_err(|(reason, text)| refused(reason, text))?;
        // Журнал хранит один вид RedBefore на событие: первый предмет
        // записывается, остальные красные названы в выводе.
        println!("red-before: detected {}", found[0]);
        if found.len() > 1 {
            println!(
                "red-before: also red on the parent: {}",
                found[1..].join(", ")
            );
        }
        let all: Vec<String> = found.iter().map(|s| crate::format::string(s)).collect();
        crate::outcome::data("red_before_detected", format!("[{}]", all.join(",")));
        proofs.push(Proof::RedBefore(found[0].clone()));
    }
    Ok(())
}

/// Что прошла работа к приземлению: дерево и вердикт полной калитки, коммит (хэш или `self`) и
/// доказательства.
#[derive(Clone)]
pub(crate) struct Passed<'a> {
    pub(crate) tree: String,
    pub(crate) verdict: GateVerdict,
    pub(crate) commit: &'a str,
    pub(crate) proofs: Vec<Proof>,
}

impl<'a> Passed<'a> {
    /// Работа до вердикта калитки: вместо вердикта заглушка, которую свёртка не читает.
    pub(crate) fn pending(tree: String, commit: &'a str, proofs: Vec<Proof>) -> Self {
        Passed {
            tree,
            verdict: GateVerdict::Prose("rehearsal: the full gate is running".to_owned()),
            commit,
            proofs,
        }
    }
}

/// События приземления (решение 42): started пишется здесь же, вместе с gate и
/// landed — церемония не стоит отдельного коммита за started. Работа, начатая
/// прежним work start, уже несёт started, и второй не пишется. `commit` — хэш
/// коммита или `self` (ADR-2026-063). `landing` — итог проверки прав: gate и
/// landed называют профиль (w-landing-executor) и несут пометку начального
/// приземления (w-admission-bootstrap).
pub(crate) fn landing_events(
    number: &str,
    stage: Stage,
    passed: Passed<'_>,
    landing: &crate::land_rights::Landing,
) -> Vec<Event> {
    let Passed {
        tree,
        verdict,
        commit,
        proofs,
    } = passed;
    let executor = landing.executor.as_str();
    let at = time::now();
    let subject = || Subject::Work(number.to_owned());
    let mut events = Vec::new();
    if stage == Stage::Planned {
        // Работа без захвата: автор — приземляющий исполнитель.
        let started = Kind::Started {
            executor: Some(executor.to_owned()),
        };
        events.push(Event::new(subject(), at.clone(), started));
    }
    let mark = |event: Event| {
        if landing.bootstrap {
            event.bootstrapped()
        } else {
            event
        }
    };
    events.push(mark(Event::new(
        subject(),
        at.clone(),
        Kind::Gate {
            gate: "commit".to_owned(),
            tree: tree.clone(),
            verdict,
            executor: Some(executor.to_owned()),
        },
    )));
    events.push(mark(Event::new(
        subject(),
        at,
        Kind::Landed {
            commit: commit.to_owned(),
            tree,
            evidence: Evidence::Gate,
            proofs,
            executor: Some(executor.to_owned()),
        },
    )));
    events
}
