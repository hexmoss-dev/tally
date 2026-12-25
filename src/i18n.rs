//! Tally's strings, from its own Fluent catalog: English is compiled in and
//! translations load from `locale/<language>/tally.ftl` in the data folders.

pub use meridian_i18n;

pub static CATALOG: meridian_i18n::Catalog =
    meridian_i18n::Catalog::new("tally", include_str!("../locale/en-US/tally.ftl"));

#[macro_export]
macro_rules! tr {
    ($($message:tt)+) => {
        $crate::i18n::meridian_i18n::tr!(@ $crate::i18n::CATALOG, $($message)+)
    };
}
