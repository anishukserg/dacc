//! Приземление работы: проверки коммита, доказательства, полный ярус калитки.

use crate::code;
use crate::land_independence::{self, Author};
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
            "--commit" => revision = value.to_owned(),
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
    let trailer = format!("Dacc-Work: {id}");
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
    let (gate_verdict, prose) = full_gate_run(&context.repo, &commit).map_err(|problem| {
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
    let verdict = structured(&gate_verdict);
    let area = work.area(id)?;
    let events = landing_events(&number, stage, tree, verdict, &commit, proofs, &landing);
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

/// Полный ярус закрытия работы (решение 33): выгружает дерево коммита и
/// исполняет `gate --full` — ярус коммита плюс MSRV и зависимости. Вердикт
/// калитки и его проза: приземление сохраняет их как доказательство для хэша
/// дерева. Вердикт обязательно с `msrv`: ярус коммита работу не приземляет.
pub(crate) fn full_gate_run(
    repo: &git::Repo,
    commit: &str,
) -> Result<(gate::Verdict, String), String> {
    // Замок выгрузки — от стирания каталога до конца калитки (работа
    // w-gate-export-lock): параллельное приземление в этом каталоге git не
    // подменит файлы, на которых идут шаги. Замок сборки берёт сама калитка.
    let export = gate::ExportLock::acquire(repo)?;
    let tree = repo.git_dir.join(layout::COMMIT_TREE_DIR).join("land");
    hooks::export_commit(repo, commit, &tree, &export)?;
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
        skipped: verdict
            .skipped
            .iter()
            .map(|step| step.to_string())
            .collect(),
        attacks: verdict.attacks.unwrap_or(0),
        msrv: verdict.msrv.clone(),
    }
}

/// Разбор одного флага вида доказательства: предмет непустой, вид назван один раз.
pub(crate) fn proof_flag(proofs: &mut Vec<Proof>, flag: &str, value: &str) -> Result<(), Refusal> {
    let build: fn(String) -> Proof = match flag {
        "--red-before" => Proof::RedBefore,
        "--mutation-proof" => Proof::MutationProof,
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
/// коммитам работы; красный прогон на родителе, зелёный — на приземляемом дереве.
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
    let plan = if named || needs_red_before {
        crate::red_range::plan(repo, commit, id)
    } else {
        crate::red_range::Plan::At(commit.to_owned())
    };
    if let crate::red_range::Plan::At(at) = &plan {
        if at != commit {
            println!(
                "red-before: the landing commit changes nothing outside the registry; the proof is taken from commit {} of the work",
                short(at)
            );
        }
    }
    if let crate::red_range::Plan::Range(range) = &plan {
        println!(
            "red-before: {} commits of the work; the red run is on {}, the parent of the oldest one that changes files outside the registry",
            range.len(),
            short(range.base())
        );
    }
    for proof in proofs.iter() {
        if let Proof::RedBefore(subject) = proof {
            match &plan {
                crate::red_range::Plan::At(at) => proof::red_before_proves(repo, at, subject),
                crate::red_range::Plan::Range(range) => {
                    crate::red_range::proves(repo, range, subject)
                }
            }
            .map_err(|(reason, text)| refused(reason, text))?;
        }
    }
    if needs_red_before && !named {
        let found = match &plan {
            crate::red_range::Plan::At(at) => crate::red_detect::detect(repo, at, id),
            crate::red_range::Plan::Range(range) => crate::red_range::detect(repo, range, id),
        }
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

/// События приземления (решение 42): started пишется здесь же, вместе с gate и
/// landed — церемония не стоит отдельного коммита за started. Работа, начатая
/// прежним work start, уже несёт started, и второй не пишется. `commit` — хэш
/// коммита или `self` (ADR-2026-063). `landing` — итог проверки прав: gate и
/// landed называют профиль (w-landing-executor) и несут пометку начального
/// приземления (w-admission-bootstrap).
pub(crate) fn landing_events(
    number: &str,
    stage: Stage,
    tree: String,
    verdict: GateVerdict,
    commit: &str,
    proofs: Vec<Proof>,
    landing: &crate::land_rights::Landing,
) -> Vec<Event> {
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
