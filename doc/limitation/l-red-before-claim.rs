use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-red-before-claim",
    title: NonEmptyStr::new("Падение до починки остаётся заявлением"),
    violated: NonEmptyStr::new(
        "RedBefore подтверждает, что названный тест существует в дереве и исполняется калиткой, но само его падение до починки механически не проверяется: состояние «до» не сохраняется."
    );
    status: LimitationStatus::Resolved(crate::work::w_red_before_runs)
);
