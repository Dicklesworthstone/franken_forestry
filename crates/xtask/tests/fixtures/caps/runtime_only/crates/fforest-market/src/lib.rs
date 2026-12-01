mod alias;
pub fn direct() {
    let _ = asupersync::Cx::current();
}
pub fn child() {
    fforest_runtime::open_child_region();
}
