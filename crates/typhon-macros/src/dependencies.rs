//! Declare explicit dependency markers for individual build targets.

/// Acknowledge dependencies used by other targets without disabling `unused_crate_dependencies`.
///
/// Each local crate name expands to `use ::name as _;`. Apply `#[cfg]` to the invocation when
/// the dependencies are conditional.
///
/// ```
/// use typhon_macros::unused_deps;
///
/// unused_deps![core, std,];
/// ```
///
/// A local module cannot stand in for an external crate.
///
/// ```compile_fail,E0432
/// use typhon_macros::unused_deps;
///
/// mod local {}
/// unused_deps![local];
/// ```
#[macro_export]
macro_rules! unused_deps {
    ($($dependency:ident),+ $(,)?) => {
        $(use ::$dependency as _;)+
    };
}
