//! Приземление работы: проверки коммита, доказательства, полный ярус калитки.

use crate::code;
use crate::work::{message, refused, short, stage_text, usage, work_number, Refusal};
use crate::work_context::Context;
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
    let stage = context.journal.stage(&number);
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
    let root = &context.repo.root;
    let object = format!("{revision}^{{commit}}");
    let commit =
        git::read(root, &["rev-parse", "--verify", "--quiet", &object]).ok_or_else(|| {
            refused(
                code::REVISION_NOT_COMMIT,
                format!("revision {revision} is not a commit"),
            )
        })?;
    if !git::succeeds(root, &["merge-base", "--is-ancestor", &commit, "HEAD"]) {
        return Err(refused(
            code::COMMIT_NOT_ANCESTOR,
            format!("commit {} is not in the history of HEAD", short(&commit)),
        ));
    }
    let trailer = format!("Dacc-Work: {id}");
    let body = git::read(root, &["log", "-1", "--format=%B", &commit]).unwrap_or_default();
    if !body.lines().any(|line| line == trailer) {
        return Err(refused(
            code::COMMIT_NOT_BASED,
            format!(
                "commit {} is not based on work {id}: it has no `{trailer}` trailer",
                short(&commit)
            ),
        ));
    }
    // Права профиля (w-landing-right-enforced, w-loosen-right): приземление и,
    // для коммита, ослабляющего храповик, право loosen. Проверка стоит до
    // красных прогонов: профиль без права не тратит на них время.
    crate::land_rights::check(&context.repo, id, &commit)?;
    // Гарантия «тест падал до починки» получает исполнителя (работа
    // w-evidence-land): дефект — происхождение Divergence — или необратимое
    // изменение не приземляются без вида доказательства RedBefore. Если
    // --red-before не назван, доказательство ищется само (работа
    // w-executor-config, ADR-2026-063): красные на родителе тесты коммита.
    let needs_red_before =
        work.defect || matches!(work.radius.as_deref(), Some("persistent" | "irreversible"));
    let named = proofs
        .iter()
        .any(|proof| matches!(proof, Proof::RedBefore(_)));
    // RedBefore исполняется (работы w-red-before-exists, w-red-before-test и
    // w-red-before-runs): тест дерева коммита с точным именем и атрибутом
    // запускается на родителе с наложенными тестовыми файлами коммита и обязан
    // не пройти там. Названный явно автопоиск пропускает.
    for proof in &proofs {
        if let Proof::RedBefore(subject) = proof {
            proof::red_before_proves(&context.repo, &commit, subject)
                .map_err(|(reason, text)| refused(reason, text))?;
        }
    }
    if needs_red_before && !named {
        let found = crate::red_detect::detect(&context.repo, &commit)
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
    let journal = context.repo.config.journal_dir();
    let tree = proof::content_hash(root, &journal, &commit).ok_or_else(|| {
        usage(
            code::TREE_NOT_READ,
            format!("the tree of commit {} cannot be read", short(&commit)),
        )
    })?;
    let verdict = full_gate_verdict(&context.repo, &commit).map_err(|problem| {
        refused(
            code::FULL_TIER_FAILED,
            format!(
                "the full gate tier did not pass on commit {}: {problem}",
                short(&commit)
            ),
        )
    })?;
    let area = work.area(id)?;
    let at = time::now();
    // Решение 42: started пишется здесь же, вместе с gate и landed — церемония
    // перестаёт быть отдельным коммитом за событие started. Работа, начатая
    // прежним work start, уже несёт started, и второй не пишется.
    let mut events = Vec::new();
    if stage == Stage::Planned {
        events.push(Event::new(
            Subject::Work(number.clone()),
            at.clone(),
            Kind::Started,
        ));
    }
    events.push(Event::new(
        Subject::Work(number.clone()),
        at.clone(),
        Kind::Gate {
            gate: "commit".to_owned(),
            tree: tree.clone(),
            verdict,
        },
    ));
    events.push(Event::new(
        Subject::Work(number),
        at,
        Kind::Landed {
            commit: commit.clone(),
            tree,
            evidence: Evidence::Gate,
            proofs,
        },
    ));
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
/// структурный и обязательно с `msrv`: ярус коммита работу не приземляет.
fn full_gate_verdict(repo: &git::Repo, commit: &str) -> Result<GateVerdict, String> {
    let tree = repo.git_dir.join(layout::COMMIT_TREE_DIR).join("land");
    hooks::export_commit(repo, commit, &tree)?;
    let args = gate::land_args(&repo.root, commit, &tree);
    let (code, prose, structured) = gate::run_for_proof(&args, false);
    if code != 0 {
        return Err(prose);
    }
    let verdict = structured.ok_or_else(|| "the gate returned no structured verdict".to_owned())?;
    let Some(msrv) = verdict.msrv.clone() else {
        return Err("the gate ran the commit tier, not the full tier — no msrv".to_owned());
    };
    Ok(GateVerdict::Structured {
        passed: verdict.passed,
        total: verdict.total,
        skipped: verdict
            .skipped
            .iter()
            .map(|step| step.to_string())
            .collect(),
        attacks: verdict.attacks.unwrap_or(0),
        msrv: Some(msrv),
    })
}
