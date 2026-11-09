//! Храповик состояний ограничений в настоящем реестре, собранном `cargo build` (дефект, работа
//! w-1-1-0-limitation-ratchet, ADR-2026-078): ограничение Live, все объявляющие работы которого
//! приземлены, и ограничение Resolved(w), где w не приземлена или не объявляет его, не собираются,
//! а сообщение называет запись, случай и следующий шаг. Что остаётся честным — ограничение Live со
//! снятой, начатой или запланированной работой, принятое, объявленное приземлённой работой снятое, —
//! собирается. Состояние работы — свёртка журнала, а не поле записи, поэтому проверка — сборка, в
//! обеих формах реестра: прямой (слои `dacc-*`) и на одном фасаде `dacc`.

#[path = "support/facade_registry.rs"]
mod facade_registry;
#[path = "support/limitation_registry.rs"]
mod limitation_registry;
#[path = "support/registry_build.rs"]
mod registry_build;
use limitation_registry::{
    builds, refused, registry, Limitation, Origin, State, Status, Work, FORMS,
};

/// Сообщения отказа, называющие запись `slug`; начала их различают случаи.
fn live_yet_landed(slug: &str) -> String {
    format!("the limitation {slug} is Live, but every work that declares it has landed: mark it Resolved")
}

fn resolved_unlanded(slug: &str) -> String {
    format!("the limitation {slug} is Resolved by a work that has not landed")
}

fn resolved_wrong_origin(slug: &str) -> String {
    format!("the limitation {slug} is Resolved by a work that does not declare it")
}

/// Ни одно из трёх сообщений храповика не называет `slug`.
fn names_nothing_of_the_ratchet(slug: &str, text: &str, case: &str) {
    for message in [
        live_yet_landed(slug),
        resolved_unlanded(slug),
        resolved_wrong_origin(slug),
    ] {
        assert!(!text.contains(&message), "{case}: {slug}: {text}");
    }
}

/// Делит отказ на случай и соседей: `named` отказаны именно этим сообщением, остальные записи
/// реестра храповик не называет.
fn only_these_are_named(text: &str, message: fn(&str) -> String, named: &[&str], all: &[&str]) {
    assert!(text.contains("E0080"), "{text}");
    for slug in all {
        if named.contains(slug) {
            assert!(text.contains(&message(slug)), "{slug}: {text}");
        } else {
            names_nothing_of_the_ratchet(slug, text, "neighbour");
        }
    }
}

/// Ограничение Live, все объявляющие работы которого приземлены, не собирается, и сообщение называет
/// запись и следующий шаг: отметить её Resolved. Приземлена и работа из истории; начатая рядом
/// работа ограничение держит живым, и его сообщение не называет. Название теста — доказательство
/// `--red-before` дефекта: до починки реестр с такой записью собирался.
#[test]
fn a_live_limitation_with_every_declaring_work_landed_is_refused() {
    for form in FORMS {
        let root = registry(
            form,
            "live-landed",
            &[
                Limitation("l-landed", Status::Live),
                Limitation("l-history", Status::Live),
                Limitation("l-open", Status::Live),
            ],
            &[
                Work("w-landed", Origin::Divergence("l-landed"), State::Landed),
                Work(
                    "w-history",
                    Origin::Divergence("l-history"),
                    State::LandedFromHistory,
                ),
                Work("w-open", Origin::Divergence("l-open"), State::Started),
            ],
        );
        let text = refused(form, &root);
        only_these_are_named(
            &text,
            live_yet_landed,
            &["l-landed", "l-history"],
            &["l-landed", "l-history", "l-open"],
        );
    }
}

/// Приземлённая работа рядом со снятой всё равно закрывает ограничение: снятая попытка о починке не
/// говорит, а приземление несёт доказательство. Начатая рядом работа ограничение оставляет живым.
#[test]
fn a_landed_work_beside_an_abandoned_one_still_closes_a_live_limitation() {
    for form in FORMS {
        let root = registry(
            form,
            "live-mixed",
            &[
                Limitation("l-mixed", Status::Live),
                Limitation("l-reopened", Status::Live),
            ],
            &[
                Work("w-landed", Origin::Divergence("l-mixed"), State::Landed),
                Work("w-dropped", Origin::Divergence("l-mixed"), State::Abandoned),
                Work("w-done", Origin::Divergence("l-reopened"), State::Landed),
                Work("w-again", Origin::Divergence("l-reopened"), State::Started),
            ],
        );
        let text = refused(form, &root);
        only_these_are_named(
            &text,
            live_yet_landed,
            &["l-mixed"],
            &["l-mixed", "l-reopened"],
        );
    }
}

/// Живое ограничение, которое честно живо, собирается: все объявляющие работы сняты (так у
/// инструмента, чью сборку блокирует его же храповик), работа запланирована или начата.
#[test]
fn a_live_limitation_that_is_still_open_builds() {
    for form in FORMS {
        let root = registry(
            form,
            "live-open",
            &[
                Limitation("l-abandoned", Status::Live),
                Limitation("l-planned", Status::Live),
                Limitation("l-started", Status::Live),
            ],
            &[
                Work(
                    "w-abandoned",
                    Origin::Divergence("l-abandoned"),
                    State::Abandoned,
                ),
                Work("w-planned", Origin::Divergence("l-planned"), State::Planned),
                Work("w-started", Origin::Divergence("l-started"), State::Started),
            ],
        );
        builds(form, &root);
    }
}

/// Живое ограничение без объявляющей работы отказывает старым утверждением, которое не названо по
/// записи; храповик о нём молчит: «все работы приземлены» было бы верно для пустого набора, а
/// следующий шаг у такой записи другой — объявить работу, а не отметить снятой.
#[test]
fn a_live_limitation_without_a_declaring_work_keeps_the_old_message() {
    for form in FORMS {
        let root = registry(
            form,
            "live-bare",
            &[Limitation("l-bare", Status::Live)],
            &[],
        );
        let text = refused(form, &root);
        assert!(
            text.contains("a limitation is not declared by a Divergence work"),
            "{text}"
        );
        names_nothing_of_the_ratchet("l-bare", &text, "bare");
    }
}

/// Resolved(w), где w приземлена и объявляет ограничение — работой Divergence, названной его
/// slug, — собирается; приземлена может быть и работа из истории. Работа Defect, которой записи
/// ограничения не назвать, ограничение снимает, как велит ADR-2026-078, и снимает не одно.
/// Принятое ограничение храповика не касается.
#[test]
fn a_resolved_limitation_by_a_landed_declaring_work_builds() {
    for form in FORMS {
        let root = registry(
            form,
            "resolved-ok",
            &[
                Limitation("l-fixed", Status::Resolved("w-fixed")),
                Limitation("l-history", Status::Resolved("w-history")),
                Limitation("l-defect-a", Status::Resolved("w-defect")),
                Limitation("l-defect-b", Status::Resolved("w-defect")),
                Limitation("l-accepted", Status::Accepted),
            ],
            &[
                Work("w-fixed", Origin::Divergence("l-fixed"), State::Landed),
                Work(
                    "w-history",
                    Origin::Divergence("l-history"),
                    State::LandedFromHistory,
                ),
                Work("w-defect", Origin::Defect, State::Landed),
            ],
        );
        builds(form, &root);
    }
}

/// Resolved(w), где w не приземлена — запланирована, начата или снята, Divergence или Defect, —
/// не собирается: сообщение называет запись и случай «не приземлена», а не «чужая».
#[test]
fn a_resolved_limitation_by_an_unlanded_work_is_refused() {
    for form in FORMS {
        let root = registry(
            form,
            "resolved-unlanded",
            &[
                Limitation("l-planned", Status::Resolved("w-planned")),
                Limitation("l-started", Status::Resolved("w-started")),
                Limitation("l-dropped", Status::Resolved("w-dropped")),
                Limitation("l-defect", Status::Resolved("w-defect")),
                Limitation("l-landed", Status::Resolved("w-landed")),
            ],
            &[
                Work("w-planned", Origin::Divergence("l-planned"), State::Planned),
                Work("w-started", Origin::Divergence("l-started"), State::Started),
                Work(
                    "w-dropped",
                    Origin::Divergence("l-dropped"),
                    State::Abandoned,
                ),
                Work("w-defect", Origin::Defect, State::Started),
                Work("w-landed", Origin::Divergence("l-landed"), State::Landed),
            ],
        );
        let text = refused(form, &root);
        let all = [
            "l-planned",
            "l-started",
            "l-dropped",
            "l-defect",
            "l-landed",
        ];
        only_these_are_named(
            &text,
            resolved_unlanded,
            &["l-planned", "l-started", "l-dropped", "l-defect"],
            &all,
        );
        for slug in all {
            assert!(
                !text.contains(&resolved_wrong_origin(slug)),
                "{slug}: {text}"
            );
        }
    }
}

/// Resolved(w), где w приземлена, но не объявляет ограничение — иное происхождение или Divergence
/// другого ограничения, — не собирается: сообщение называет случай «не объявляет». Приземление
/// такого отказа не лечит, и для неприземлённой работы чужого происхождения случай тот же.
#[test]
fn a_resolved_limitation_by_a_work_that_does_not_declare_it_is_refused() {
    for form in FORMS {
        let root = registry(
            form,
            "resolved-origin",
            &[
                Limitation("l-spec", Status::Resolved("w-spec")),
                Limitation("l-spec-planned", Status::Resolved("w-spec-planned")),
                Limitation("l-foreign", Status::Resolved("w-owner")),
                Limitation("l-owner", Status::Resolved("w-owner")),
            ],
            &[
                Work("w-spec", Origin::Specification, State::Landed),
                Work("w-spec-planned", Origin::Specification, State::Planned),
                Work("w-owner", Origin::Divergence("l-owner"), State::Landed),
            ],
        );
        let text = refused(form, &root);
        let all = ["l-spec", "l-spec-planned", "l-foreign", "l-owner"];
        only_these_are_named(
            &text,
            resolved_wrong_origin,
            &["l-spec", "l-spec-planned", "l-foreign"],
            &all,
        );
        for slug in all {
            assert!(!text.contains(&resolved_unlanded(slug)), "{slug}: {text}");
        }
    }
}

/// Принятое ограничение храповик не судит: со снятой работой Divergence оно собирается, а с
/// приземлённой отказывает прежним сообщением о двух состояниях, не храповика.
#[test]
fn an_accepted_limitation_is_judged_as_before() {
    for form in FORMS {
        let quiet = registry(
            form,
            "accepted-quiet",
            &[Limitation("l-accepted", Status::Accepted)],
            &[Work(
                "w-dropped",
                Origin::Divergence("l-accepted"),
                State::Abandoned,
            )],
        );
        builds(form, &quiet);
        let claimed = registry(
            form,
            "accepted-claimed",
            &[Limitation("l-accepted", Status::Accepted)],
            &[Work(
                "w-landed",
                Origin::Divergence("l-accepted"),
                State::Landed,
            )],
        );
        let text = refused(form, &claimed);
        assert!(
            text.contains("the limitation l-accepted is accepted"),
            "{text}"
        );
        names_nothing_of_the_ratchet("l-accepted", &text, "accepted");
    }
}
