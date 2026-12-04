use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{Expr, ExprCall, ImplItem, ImplItemFn, ItemImpl, Path, Stmt, parse_macro_input};

/// Generates a synchronous `#[pymethods]` twin for an async PyO3 client `impl` block.
///
/// Place this attribute **above** `#[pymethods]`:
///
/// ```ignore
/// #[bugbite_python_macros::make_sync(BugzillaSync)]
/// #[pymethods]
/// impl Bugzilla { ... }
/// ```
///
/// # Behavior
/// - Emits the original `#[pymethods] impl AsyncType` block unchanged.
/// - Emits a matching `#[pymethods] impl SyncType` block with identical docstrings,
///   `#[pyo3(...)]` attributes, and parameter signatures.
/// - Methods returning `PyResult<Bound<'py, PyAny>>` have their return type rewritten
///   to `PyResult<Py<PyAny>>` and their trailing `future_into_py(py, fut)` call replaced
///   with `crate::block_on_py(py, fut)`.
/// - Constructors (`#[new]`, `#[classmethod]`) and synchronous methods/getters are
///   cloned unchanged.
#[proc_macro_attribute]
pub fn make_sync(attr: TokenStream, item: TokenStream) -> TokenStream {
    let sync_ident = parse_macro_input!(attr as Path);
    let async_impl = parse_macro_input!(item as ItemImpl);

    let mut sync_impl = async_impl.clone();
    *sync_impl.self_ty = syn::parse_quote!(#sync_ident);

    for item in &mut sync_impl.items {
        if let ImplItem::Fn(method) = item
            && returns_py_bound(method)
            && let Err(err) = transform_async_method(method)
        {
            return err.to_compile_error().into();
        }
    }

    quote! {
        #async_impl
        #sync_impl
    }
    .into()
}

/// Returns `true` for async methods returning `PyResult<Bound<'py, PyAny>>`.
fn returns_py_bound(method: &ImplItemFn) -> bool {
    method
        .sig
        .output
        .to_token_stream()
        .to_string()
        .contains("Bound")
}

/// Rewrites `-> PyResult<Bound<'py, PyAny>>` to `-> PyResult<Py<PyAny>>` and replaces
/// the trailing `future_into_py(py, fut)` call with `crate::block_on_py(py, fut)`.
fn transform_async_method(method: &mut ImplItemFn) -> syn::Result<()> {
    method.sig.output = syn::parse_quote!(-> ::pyo3::PyResult<::pyo3::Py<::pyo3::PyAny>>);

    let Some(Stmt::Expr(Expr::Call(ExprCall { func, .. }), None)) = method.block.stmts.last_mut()
    else {
        return Err(syn::Error::new_spanned(
            &method.sig,
            "async method in #[make_sync] must end with `future_into_py(py, fut)`",
        ));
    };

    let Expr::Path(expr_path) = &mut **func else {
        return Err(syn::Error::new_spanned(
            func,
            "async method in #[make_sync] must end with `future_into_py(py, fut)`",
        ));
    };

    if !expr_path
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "future_into_py")
    {
        return Err(syn::Error::new_spanned(
            expr_path,
            "async method in #[make_sync] must end with `future_into_py(py, fut)`",
        ));
    }

    **func = syn::parse_quote!({
        fn __block_on_py<F, T>(
            py: ::pyo3::Python<'_>,
            fut: F,
        ) -> ::pyo3::PyResult<::pyo3::Py<::pyo3::PyAny>>
        where
            F: ::std::future::Future<Output = ::pyo3::PyResult<T>> + ::std::marker::Send,
            T: for<'py> ::pyo3::IntoPyObject<'py> + ::std::marker::Send,
        {
            use ::pyo3::IntoPyObjectExt;
            let val = py.detach(|| ::pyo3_async_runtimes::tokio::get_runtime().block_on(fut))?;
            val.into_py_any(py)
        }
        __block_on_py
    });

    Ok(())
}
