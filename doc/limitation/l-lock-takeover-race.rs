use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-lock-takeover-race",
    title: NonEmptyStr::new("Захват протухшей блокировки гонится"),
    violated: NonEmptyStr::new(
        "Протухшую блокировку снимает ровно один ожидающий: снятие атомарно, живой держатель не теряет блокировку, а ожидание блокировки журнала не короче работы калитки под ней."
    ),
);
