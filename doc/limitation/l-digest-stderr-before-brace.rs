use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-digest-stderr-before-brace",
    title: NonEmptyStr::new("Сообщение cargo теряется без следа, когда текст stderr ложится в журнал шага перед `{`"),
    violated: NonEmptyStr::new(
        "Журнал шага nextest — один файл на stdout и stderr шага (gate/runner.rs, run_logged; так же cargo dacc run): nextest пишет пересланную строку JSON cargo и её перевод строки двумя записями, и текст stderr cargo может лечь между ними. Хвост строки (`{…}error`) digest читает: значение — сообщение cargo, хвост судится отдельной строкой. Кусок stderr ПЕРЕД `{` читать нечем: строка начинается с текста, а не с `{`, digest судит её как текст, и сообщение cargo, шедшее за этим текстом в той же строке, теряется без следа и без строки «unreadable cargo JSON line»; ошибка линковки без спана в таком журнале не называется (digest видит только build-finished success:false и итог cargo)"
    );
    status: LimitationStatus::Accepted(NonEmptyStr::new(
        "Выпуск 1.2. Дешёвое лечение — искать `{\"reason\":` после текстового префикса строки и читать остаток как сообщение cargo. Не сейчас: строки вывода тестов (паника, захваченный stdout) могут нести JSON cargo, и digest принял бы их за сообщения сборки; надёжно различить позволят раздельные журналы stdout и stderr шага (gate/runner.rs, run_logged; access/run.rs): тогда строка cargo не рвётся и этот случай, и разрыв после значения исчезают. Они же меняют контракт единого журнала — digest, окно строк калитки, хвост журнала и `cargo dacc run` — а порядка строк между двумя файлами нет; это отдельная работа после 1.2. До неё сообщение, потерянное так, остаётся в самом журнале шага (target/gate-tree), а итог cargo и build-finished дают digest провал."
    ))
);
