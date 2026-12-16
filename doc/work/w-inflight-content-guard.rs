use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-inflight-content-guard",
    title: NonEmptyStr::new("Калитка называет контент in-flight работы в ответе коммита"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Request(crate::intake::i_inflight_content),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc commit, получивший контентные пути работы, у которой висит снимок ревью (refs/dacc/reviewed/<w>), отвечает строкой-предупреждением с именем работы и порядком: дерево коммита совпадает со снимком — ревью называет этот коммит; расходится — ревью снимка не приземлится, нужен новый снимок или ревью этого коммита, либо приземление одним коммитом (work done <w> -- пути). Коммит проходит; без снимка — без предупреждения (законный поток: коммиты с трейлером работы и ревью по коммиту). Форма — предупреждение без ключа и ручки: решение работы. Тест на воспроизведении кейса w-cfg-test-stmt (снимок, затем контентный коммит с другим деревом) и контроль без снимка."),
);
