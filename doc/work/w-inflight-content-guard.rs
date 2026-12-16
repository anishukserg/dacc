use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-inflight-content-guard",
    title: NonEmptyStr::new("Калитка называет контент in-flight работы в ответе коммита"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Request(crate::intake::i_inflight_content),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc commit, получивший контентные пути работы, у которой висит снимок ревью (refs/dacc/reviewed/<w>), отвечает строкой с именем работы и порядком. Если дерево коммита совпадает со снимком с теми же прощениями, что у привязки ревью, ревью называет этот коммит, а не снимок. Если расходится, ревью снимка не приземлится: ревью должно назвать коммит истории (этот или последующий контентный), а снимок служит только для чтения. Коммит записи проверки (<doc>/review/), журнала и плановых записей проходит без строки. Без снимка строки нет. Коммит проходит всегда. Форма — предупреждение без ключа и ручки, это решение работы. Тесты: воспроизведение кейса w-cfg-test-stmt; коммит записи проверки при висящем снимке; контроль без снимка."),
);
