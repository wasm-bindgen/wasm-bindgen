use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::str::Chars;
use std::{char, iter};

use ast::OperationKind;
use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream, Result as SynResult};
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::Token;
use syn::{ItemFn, Lit, MacroDelimiter, ReturnType};
use wasm_bindgen_shared::identifier::{is_js_keyword, is_non_value_js_keyword, is_valid_ident};

use crate::ast::{self, ThreadLocal};
use crate::encode;
use crate::hash::ShortHash;
use crate::ClassMarker;
use crate::Diagnostic;

thread_local!(static ATTRS: AttributeParseState = Default::default());

/// Return an [`Err`] if the given string contains a comment close syntax (`*/``).
fn check_js_comment_close(str: &str, span: Span) -> Result<(), Diagnostic> {
    if str.contains("*/") {
        Err(Diagnostic::span_error(
            span,
            "contains comment close syntax",
        ))
    } else {
        Ok(())
    }
}

/// Return an [`Err`] if the given string is a JS keyword or contains a comment close syntax (`*/``).
fn check_invalid_type(str: &str, span: Span) -> Result<(), Diagnostic> {
    if is_js_keyword(str) {
        return Err(Diagnostic::span_error(span, "collides with JS keyword"));
    }
    check_js_comment_close(str, span)?;
    Ok(())
}

#[derive(Default)]
struct AttributeParseState {
    parsed: Cell<usize>,
    checks: Cell<usize>,
    unused_attrs: RefCell<Vec<UnusedState>>,
    conflicting_attrs: RefCell<Vec<ConflictState>>,
}

struct UnusedState {
    error: bool,
    ident: Ident,
}

/// An option that is ignored because a conflicting one is also set.
struct ConflictState {
    ignored: Ident,
    used: &'static str,
}

/// Parsed attributes from a `#[wasm_bindgen(..)]`.
#[cfg_attr(feature = "extra-traits", derive(Debug))]
pub struct BindgenAttrs {
    /// List of parsed attributes
    pub attrs: Vec<(Cell<bool>, BindgenAttr)>,
}

/// A list of identifiers representing the namespace prefix of an imported
/// function or constant, or for exported types.
///
/// The list is guaranteed to be non-empty and not start with a non-value JS keyword
/// (except for "default", which is allowed as a special case).
#[cfg_attr(feature = "extra-traits", derive(Debug))]
#[derive(Clone)]
pub struct JsNamespace(Vec<String>);

macro_rules! attrgen {
    ($mac:ident) => {
        $mac! {
            (catch, false, Catch(Span)),
            (constructor, false, Constructor(Span)),
            (method, false, Method(Span)),
            (r#this, false, This(Span)),
            (static_method_of, false, StaticMethodOf(Span, syn::TypePath)),
            (js_namespace, false, JsNamespace(Span, JsNamespace, Vec<Span>)),
            (module, true, Module(Span, String, Span)),
            (raw_module, true, RawModule(Span, String, Span)),
            (inline_js, true, InlineJs(Span, String, Span)),
            (getter, false, Getter(Span, Option<String>)),
            (setter, false, Setter(Span, Option<String>)),
            (indexing_getter, false, IndexingGetter(Span)),
            (indexing_setter, false, IndexingSetter(Span)),
            (indexing_deleter, false, IndexingDeleter(Span)),
            (structural, false, Structural(Span)),
            (r#final, false, Final(Span)),
            (readonly, false, Readonly(Span)),
            (js_name, false, JsName(Span, String, Span)),
            (js_class, false, JsClass(Span, String, Span)),
            (reexport, false, Reexport(Span, Option<String>)),
            (inspectable, false, Inspectable(Span)),
            (is_type_of, false, IsTypeOf(Span, ast::IsTypeOf)),
            (extends, false, Extends(Span, syn::Path)),
            (extends_js_class, false, ExtendsJsClass(Span, String, Span)),
            (extends_js_namespace, false, ExtendsJsNamespace(Span, JsNamespace, Vec<Span>)),
            (reinit, false, Reinit(Span, String, Span)),
            (no_deref, false, NoDeref(Span)),
            (no_upcast, false, NoUpcast(Span)),
            (no_promising, false, NoPromising(Span)),
            (no_into_js_generic, false, NoIntoJsGeneric(Span)),
            (no_from_js_value, false, NoFromJsValue(Span)),
            (vendor_prefix, false, VendorPrefix(Span, Ident)),
            (variadic, false, Variadic(Span)),
            (typescript_custom_section, false, TypescriptCustomSection(Span)),
            (skip_typescript, false, SkipTypescript(Span)),
            (skip_jsdoc, false, SkipJsDoc(Span)),
            (private, false, Hide(Span)),
            (fallback, false, Fallback(Span)),
            (main, false, Main(Span)),
            (start, false, Start(Span)),
            (experimental_tokio, false, ExperimentalTokio(Span, Option<String>)),
            (wasm_bindgen, false, WasmBindgen(Span, syn::Path)),
            (js_sys, false, JsSys(Span, syn::Path)),
            (wasm_bindgen_futures, false, WasmBindgenFutures(Span, syn::Path)),
            (skip, false, Skip(Span)),
            (slice_to_array, false, SliceToArray(Span)),
            (slice, false, Slice(Span, Ident)),
            (vec, false, Vec(Span, Ident)),
            (typescript_type, false, TypeScriptType(Span, String, Span)),
            (getter_with_clone, false, GetterWithClone(Span)),
            (static_string, false, StaticString(Span)),
            (thread_local, false, ThreadLocal(Span)),
            (thread_local_v2, false, ThreadLocalV2(Span)),
            (unchecked_return_type, true, ReturnType(Span, String, Span)),
            (return_description, true, ReturnDesc(Span, String, Span)),
            (unchecked_param_type, true, ParamType(Span, String, Span)),
            (unchecked_optional_param_type, true, OptionalParamType(Span, String, Span)),
            (param_description, true, ParamDesc(Span, String, Span)),

            // Opt-in to the experimental per-monomorphisation generic import
            // codegen path (interpreter-discovered, marker-terminated) instead
            // of the type-erasure path.
            (experimental_generic_mono, true, GenericPerMono(Span)),

            // For testing purposes only.
            (assert_no_shim, false, AssertNoShim(Span)),

            // JSPI attributes
            (jspi, false, Jspi(Span)),
            (suspending, false, Suspending(Span)),
        }
    };
}

macro_rules! methods {
    ($(($name:ident, $invalid_unused:literal, $variant:ident($($contents:tt)*)),)*) => {
        $(methods!(@method $name, $variant($($contents)*));)*

        fn enforce_used(self) -> Result<(), Diagnostic> {
            // Account for the fact this method was called
            ATTRS.with(|state| state.checks.set(state.checks.get() + 1));

            let mut errors = Vec::new();
            for (used, attr) in self.attrs.iter() {
                if used.get() {
                    continue
                }
                let span = match attr {
                    $(BindgenAttr::$variant(span, ..) => span,)*
                };
                errors.push(Diagnostic::span_error(*span, "unused wasm_bindgen attribute"));
            }
            Diagnostic::from_vec(errors)
        }

        fn check_used(self) {
            // Account for the fact this method was called
            ATTRS.with(|state| {
                state.checks.set(state.checks.get() + 1);

                state.unused_attrs.borrow_mut().extend(
                    self.attrs
                    .iter()
                    .filter_map(|(used, attr)| if used.get() { None } else { Some(attr) })
                    .map(|attr| {
                        match attr {
                            $(BindgenAttr::$variant(span, ..) => {
                                UnusedState {
                                    error: $invalid_unused,
                                    ident: syn::parse_quote_spanned!(*span => $name)
                                }
                            })*
                        }
                    })
                );
            });
        }
    };

    (@method $name:ident, $variant:ident(Span, String, Span)) => {
        pub(crate) fn $name(&self) -> Option<(&str, Span)> {
            self.attrs
                .iter()
                .find_map(|a| match &a.1 {
                    BindgenAttr::$variant(_, s, span) => {
                        a.0.set(true);
                        Some((&s[..], *span))
                    }
                    _ => None,
                })
        }
    };

    (@method $name:ident, $variant:ident(Span, JsNamespace, Vec<Span>)) => {
        pub(crate) fn $name(&self) -> Option<(JsNamespace, &[Span])> {
            self.attrs
                .iter()
                .find_map(|a| match &a.1 {
                    BindgenAttr::$variant(_, ss, spans) => {
                        a.0.set(true);
                        Some((ss.clone(), &spans[..]))
                    }
                    _ => None,
                })
        }
    };

    (@method $name:ident, $variant:ident(Span, $($other:tt)*)) => {
        #[allow(unused)]
        pub(crate) fn $name(&self) -> Option<&$($other)*> {
            self.attrs
                .iter()
                .find_map(|a| match &a.1 {
                    BindgenAttr::$variant(_, s) => {
                        a.0.set(true);
                        Some(s)
                    }
                    _ => None,
                })
        }
    };

    (@method $name:ident, $variant:ident($($other:tt)*)) => {
        #[allow(unused)]
        pub(crate) fn $name(&self) -> Option<&$($other)*> {
            self.attrs
                .iter()
                .find_map(|a| match &a.1 {
                    BindgenAttr::$variant(s) => {
                        a.0.set(true);
                        Some(s)
                    }
                    _ => None,
                })
        }
    };
}

impl BindgenAttrs {
    /// Find and parse the wasm_bindgen attributes.
    fn find(attrs: &mut Vec<syn::Attribute>) -> Result<BindgenAttrs, Diagnostic> {
        let mut ret = BindgenAttrs::default();
        loop {
            let pos = attrs
                .iter()
                .enumerate()
                .find(|&(_, m)| m.path().segments[0].ident == "wasm_bindgen")
                .map(|a| a.0);
            let pos = match pos {
                Some(i) => i,
                None => break,
            };
            let attr = attrs.remove(pos);
            let tokens = match attr.meta {
                syn::Meta::Path(_) => continue,
                syn::Meta::List(syn::MetaList {
                    delimiter: MacroDelimiter::Paren(_),
                    tokens,
                    ..
                }) => tokens,
                syn::Meta::List(_) | syn::Meta::NameValue(_) => {
                    bail_span!(attr, "malformed #[wasm_bindgen] attribute")
                }
            };
            let mut attrs: BindgenAttrs = syn::parse2(tokens)?;
            ret.attrs.append(&mut attrs.attrs);
            attrs.check_used();
        }
        // Validate the shape of any computed-key (`[Symbol.<ident>]`) value
        // appearing in `js_name`. Position-specific rejection (e.g. on
        // structs) happens later at the convert sites; here we only enforce
        // the global shape so that an unrelated attribute typo is reported at
        // the value's span.
        for (_, attr) in &ret.attrs {
            if let BindgenAttr::JsName(_, value, span) = attr {
                validate_computed_key("js_name", value, *span)?;
            }
        }
        Ok(ret)
    }

    fn get_thread_local(&self) -> Result<Option<ThreadLocal>, Diagnostic> {
        let mut thread_local = self.thread_local_v2().map(|_| ThreadLocal::V2);

        if let Some(span) = self.thread_local() {
            if thread_local.is_some() {
                return Err(Diagnostic::span_error(
                    *span,
                    "`thread_local` can't be used with `thread_local_v2`",
                ));
            } else {
                thread_local = Some(ThreadLocal::V1)
            }
        }

        Ok(thread_local)
    }

    /// Like [`Self::js_name`], but rejects computed-key (`[Symbol.<ident>]`)
    /// values with a position-specific error message. Used by syntactic
    /// positions that don't make sense as a JS-side symbol property
    /// (structs, enums, types, statics, free functions, function args).
    fn js_name_no_symbol(&self, position: &str) -> Result<Option<&str>, Diagnostic> {
        match self.js_name() {
            Some((value, span)) if is_computed_key(value) => Err(Diagnostic::span_error(
                span,
                format!("{position} do not support symbols in js_name"),
            )),
            Some((value, _)) => Ok(Some(value)),
            None => Ok(None),
        }
    }

    attrgen!(methods);
}

impl Default for BindgenAttrs {
    fn default() -> BindgenAttrs {
        // Add 1 to the list of parsed attribute sets. We'll use this counter to
        // sanity check that we call `check_used` an appropriate number of
        // times.
        ATTRS.with(|state| state.parsed.set(state.parsed.get() + 1));
        BindgenAttrs { attrs: Vec::new() }
    }
}

impl Parse for BindgenAttrs {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let mut attrs = BindgenAttrs::default();
        if input.is_empty() {
            return Ok(attrs);
        }

        let opts = syn::punctuated::Punctuated::<_, syn::token::Comma>::parse_terminated(input)?;
        attrs.attrs = opts.into_iter().map(|c| (Cell::new(false), c)).collect();
        Ok(attrs)
    }
}

macro_rules! gen_bindgen_attr {
    ($(($method:ident, $_:literal, $($variants:tt)*),)*) => {
        /// The possible attributes in the `#[wasm_bindgen]`.
        #[cfg_attr(feature = "extra-traits", derive(Debug))]
        pub enum BindgenAttr {
            $($($variants)*,)*
        }
    }
}
attrgen!(gen_bindgen_attr);

impl Parse for BindgenAttr {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let original = input.fork();
        let attr: AnyIdent = input.parse()?;
        let attr = attr.0;
        let attr_span = attr.span();
        let attr_string = attr.to_string();
        let raw_attr_string = format!("r#{attr_string}");

        macro_rules! parsers {
            ($(($name:ident, $_:literal, $($contents:tt)*),)*) => {
                $(
                    if attr_string == stringify!($name) || raw_attr_string == stringify!($name) {
                        parsers!(
                            @parser
                            $($contents)*
                        );
                    }
                )*
            };

            (@parser $variant:ident(Span)) => ({
                return Ok(BindgenAttr::$variant(attr_span));
            });

            (@parser $variant:ident(Span, Ident)) => ({
                input.parse::<Token![=]>()?;
                // Accept either a bare ident or a string literal containing one.
                // The string-literal form lets `rustfmt` format the surrounding
                // attribute, since rustfmt only handles `name = <literal>` arms.
                let ident = if input.peek(syn::LitStr) {
                    let litstr = input.parse::<syn::LitStr>()?;
                    syn::parse_str::<Ident>(&litstr.value()).map_err(|e| {
                        syn::Error::new(litstr.span(), format!("expected an identifier: {e}"))
                    })?
                } else {
                    input.parse::<AnyIdent>()?.0
                };
                return Ok(BindgenAttr::$variant(attr_span, ident))
            });

            (@parser $variant:ident(Span, syn::TypePath)) => ({
                input.parse::<Token![=]>()?;
                // Preserve the string-literal spelling accepted by the former
                // identifier parser while also allowing generic arguments.
                let path = if input.peek(syn::LitStr) {
                    let litstr = input.parse::<syn::LitStr>()?;
                    syn::parse_str::<syn::TypePath>(&litstr.value()).map_err(|e| {
                        syn::Error::new(litstr.span(), format!("expected a type path: {e}"))
                    })?
                } else {
                    input.parse()?
                };
                return Ok(BindgenAttr::$variant(attr_span, path));
            });

            (@parser $variant:ident(Span, Option<String>)) => ({
                if input.parse::<Token![=]>().is_ok() {
                    if input.peek(syn::LitStr) {
                        let litstr = input.parse::<syn::LitStr>()?;
                        return Ok(BindgenAttr::$variant(attr_span, Some(litstr.value())))
                    }

                    let ident = input.parse::<AnyIdent>()?.0;
                    return Ok(BindgenAttr::$variant(attr_span, Some(ident.to_string())))
                } else {
                    return Ok(BindgenAttr::$variant(attr_span, None));
                }
            });

            (@parser $variant:ident(Span, syn::Path)) => ({
                input.parse::<Token![=]>()?;
                // Accept either a bare path or a string literal containing one.
                // The string-literal form lets `rustfmt` format the surrounding
                // attribute, since rustfmt only handles `name = <literal>` arms.
                let path = if input.peek(syn::LitStr) {
                    let litstr = input.parse::<syn::LitStr>()?;
                    syn::parse_str::<syn::Path>(&litstr.value()).map_err(|e| {
                        syn::Error::new(litstr.span(), format!("expected a path: {e}"))
                    })?
                } else {
                    input.parse()?
                };
                return Ok(BindgenAttr::$variant(attr_span, path));
            });

            (@parser $variant:ident(Span, syn::Expr)) => ({
                input.parse::<Token![=]>()?;
                return Ok(BindgenAttr::$variant(attr_span, input.parse()?));
            });

            (@parser $variant:ident(Span, ast::IsTypeOf)) => ({
                input.parse::<Token![=]>()?;
                // A test is no list of properties, which an array that is
                // all of an alternative would be: no array is a function.
                if is_type_test_list(input) {
                    return Err(error_at(
                        input,
                        "a test in JS is written as a type, such as `{ name: any }`",
                    ));
                }
                if let Some(span) = type_test_literal_name(input) {
                    return Err(syn::Error::new(
                        span,
                        "a property name is an identifier or a string literal",
                    ));
                }
                let is_type_of = if is_type_test(input) {
                    ast::IsTypeOf::Test(parse_type_test(input)?)
                } else {
                    ast::IsTypeOf::Expr(input.parse()?)
                };
                return Ok(BindgenAttr::$variant(attr_span, is_type_of));
            });

            (@parser $variant:ident(Span, String, Span)) => ({
                input.parse::<Token![=]>()?;
                let (val, span) = match input.parse::<syn::LitStr>() {
                    Ok(str) => (str.value(), str.span()),
                    Err(_) => {
                        let ident = input.parse::<AnyIdent>()?.0;
                        (ident.to_string(), ident.span())
                    }
                };
                return Ok(BindgenAttr::$variant(attr_span, val, span))
            });

            (@parser $variant:ident(Span, JsNamespace, Vec<Span>)) => ({
                input.parse::<Token![=]>()?;
                let (vals, spans) = match input.parse::<syn::ExprArray>() {
                    Ok(exprs) => {
                        let mut vals = vec![];
                        let mut spans = vec![];

                        for expr in exprs.elems.iter() {
                            if let syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Str(ref str),
                                ..
                            }) = expr {
                                vals.push(str.value());
                                spans.push(str.span());
                            } else {
                                return Err(syn::Error::new(expr.span(), "expected string literals"));
                            }
                        }

                        if vals.is_empty() {
                            return Err(syn::Error::new(exprs.span(), "Empty namespace lists are not allowed."));
                        }

                        (vals, spans)
                    },
                    // Try parsing as a string literal, then fall back to identifier
                    Err(_) => match input.parse::<syn::LitStr>() {
                        Ok(str) => (vec![str.value()], vec![str.span()]),
                        Err(_) => {
                            let ident = input.parse::<AnyIdent>()?.0;
                            (vec![ident.to_string()], vec![ident.span()])
                        }
                    }
                };

                let first = &vals[0];
                if is_non_value_js_keyword(first) && first != "default" {
                    let msg = format!("Namespace cannot start with the JS keyword `{}`", first);
                    return Err(syn::Error::new(spans[0], msg));
                }

                return Ok(BindgenAttr::$variant(attr_span, JsNamespace(vals), spans))
            });
        }

        attrgen!(parsers);

        Err(original.error(if attr_string.starts_with('_') {
            "unknown attribute: it's safe to remove unused attributes entirely."
        } else {
            "unknown attribute"
        }))
    }
}

/// Returns whether `name` is a computed-property-key form, i.e. it
/// starts with `[` and ends with `]`. The renderer treats such names
/// as a JS expression to splice in directly (e.g. `[Symbol.iterator]`).
pub(crate) fn is_computed_key(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && bytes[0] == b'[' && bytes[bytes.len() - 1] == b']'
}

/// Validate a string-literal value used in `js_name`. If it looks like a
/// computed key (`[...]`) we require it to be of the form
/// `[Symbol.<ident>]`. Plain identifier-shaped or dotted-path values are
/// passed through unchanged.
fn validate_computed_key(attr: &str, value: &str, span: Span) -> Result<(), Diagnostic> {
    if !is_computed_key(value) {
        return Ok(());
    }
    let inner = &value[1..value.len() - 1];
    let symbol_name = inner.strip_prefix("Symbol.");
    let ok = symbol_name
        .map(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(Diagnostic::span_error(
            span,
            format!("the only computed-key form supported in `{attr}` is `\"[Symbol.<ident>]\"`"),
        ))
    }
}

/// Whether the value of an `is_type_of` is a test in JS, which is written as
/// a TypeScript type, and not a Rust expression: alternatives joined by `|`,
/// each a class, which is the path of an imported type, an object type in
/// braces, or the two joined by `&`, with an object type among them or more
/// than one alternative. A path alone is the Rust function it always was,
/// and so is a closure, which starts with a `|` or with `move`, and a block
/// that starts as no object type does.
fn is_type_test(input: ParseStream) -> bool {
    if input.peek(Token![move]) {
        return false;
    }
    let input = input.fork();
    let mut alternatives = 0;
    let mut object = false;
    // No Rust expression starts as an object type with a property does, so
    // whatever follows one is an error of the test.
    let mut property = false;
    let mut dotted = false;
    loop {
        // A word that is no path, and a path of JS, `a.B`, are errors of a
        // test that is told by the rest of it.
        let class = if peek_type_test_class(&input) {
            if input.parse::<syn::Path>().is_err() {
                return property;
            }
            while input.peek(Token![.]) && !input.peek(Token![..]) {
                let _ = input.parse::<Token![.]>();
                if input.parse::<AnyIdent>().is_err() {
                    return property;
                }
                dotted = true;
            }
            true
        } else {
            input.parse::<AnyIdent>().is_ok()
        };
        let and =
            class && input.peek(Token![&]) && !input.peek(Token![&&]) && !input.peek(Token![&=]);
        if and {
            let _ = input.parse::<Token![&]>();
        }
        if class == and && input.peek(syn::token::Brace) {
            match skip_type_test_object(&input) {
                Ok(empty) => property |= !empty,
                Err(_) => return property,
            }
            object = true;
        } else if and || (!class && alternatives == 0) {
            // An alternative that is still to be written is an error of the
            // test once something else has shown this to be one.
            return property;
        }
        alternatives += 1;
        if input.peek(Token![|]) && !input.peek(Token![||]) && !input.peek(Token![|=]) {
            let _ = input.parse::<Token![|]>();
        } else {
            break;
        }
    }
    property
        || !dotted && (input.is_empty() || input.peek(Token![,])) && (object || alternatives > 1)
}

/// Whether what is next starts a Rust path, as the class of a test is.
fn peek_type_test_class(input: ParseStream) -> bool {
    let input = input.fork();
    let _ = input.parse::<Option<Token![::]>>();
    input.peek(syn::Ident)
        || input.peek(Token![self])
        || input.peek(Token![Self])
        || input.peek(Token![super])
        || input.peek(Token![crate])
}

/// Whether the value of an `is_type_of` starts with brackets that are the
/// whole of an alternative, which is no Rust function and no test either.
fn is_type_test_list(input: ParseStream) -> bool {
    let input = input.fork();
    let skip = |input: ParseStream| {
        let content;
        syn::bracketed!(content in input);
        content.parse::<TokenStream>()
    };
    if skip(&input).is_err() {
        return false;
    }
    input.is_empty()
        || input.peek(Token![,])
        || input.peek(Token![|]) && !input.peek(Token![||]) && !input.peek(Token![|=])
        || input.peek(Token![&]) && !input.peek(Token![&&]) && !input.peek(Token![&=])
}

/// Where the value of an `is_type_of` starts with braces that hold a literal
/// and the `:` or `?:` of a property, as no block of Rust does: a property
/// named by what is no name.
fn type_test_literal_name(input: ParseStream) -> Option<Span> {
    let name = |input: ParseStream| {
        let content;
        syn::braced!(content in input);
        // A string is a name, and so are `true` and `false`, which are
        // literals to `syn`.
        if content.peek(syn::LitStr) || content.cursor().ident().is_some() {
            return Ok(None);
        }
        let literal = content.parse::<syn::Lit>()?;
        content.parse::<Option<Token![?]>>()?;
        let named = content.peek(Token![:]) && !content.peek(Token![::]);
        Ok(named.then(|| literal.span()))
    };
    name(&input.fork()).unwrap_or(None)
}

/// Skips the braces of an object type, which hold nothing or start with a
/// property: a name and then a `:`, a `,`, a `;` or the end of the braces.
/// Tells if they hold nothing.
///
/// A block of Rust that is a name alone, `{ check }`, is so read as the
/// object type of a property that only has to be there.
fn skip_type_test_object(input: ParseStream) -> SynResult<bool> {
    let content;
    syn::braced!(content in input);
    if content.is_empty() {
        return Ok(true);
    }
    // A name is any word, `true` and `false` among them, which are literals
    // to `syn` and so are taken by the parse of a string that fails on them.
    if content.peek(syn::LitStr) {
        content.parse::<syn::LitStr>()?;
    } else {
        content.parse::<AnyIdent>()?;
    }
    let optional = content.parse::<Option<Token![?]>>()?.is_some();
    let typed = content.peek(Token![:]) && !content.peek(Token![::]);
    let alone = content.is_empty() || content.peek(Token![,]) || content.peek(Token![;]);
    if !typed && (optional || !alone) {
        return Err(content.error("no property"));
    }
    content.parse::<TokenStream>()?;
    Ok(false)
}

/// Parses an `is_type_of` that is a test in JS, as [`is_type_test`] tells it.
fn parse_type_test(input: ParseStream) -> SynResult<ast::TypeTest> {
    let mut alternatives = Vec::new();
    loop {
        alternatives.push(parse_type_test_alternative(input)?);
        let Ok(or) = input.parse::<Token![|]>() else {
            break;
        };
        if input.is_empty() || input.peek(Token![,]) {
            return Err(syn::Error::new(
                or.span,
                "expected a JS class or an object type after `|`",
            ));
        }
    }
    Ok(ast::TypeTest { alternatives })
}

fn parse_type_test_alternative(input: ParseStream) -> SynResult<ast::TypeTestAlternative> {
    let mut class = None;
    if !input.peek(syn::token::Brace) {
        class = Some(parse_type_test_class(
            input,
            "expected a JS class, an object type, or both as `Class & { .. }`",
        )?);
        if input.peek(syn::token::Brace) {
            return Err(error_at(
                input,
                "expected `&` between a class and an object type, as in `Class & { .. }`",
            ));
        }
        if let Ok(and) = input.parse::<Token![&]>() {
            if !input.peek(syn::token::Brace) {
                return Err(syn::Error::new(
                    and.span,
                    "expected an object type after `&`: \
                     the only intersection supported is `Class & { .. }`",
                ));
            }
        }
    }

    let mut properties: Vec<ast::TypeTestProperty> = Vec::new();
    if input.peek(syn::token::Brace) {
        let content;
        syn::braced!(content in input);
        while !content.is_empty() {
            let span = content.span();
            let property = parse_type_test_property(&content)?;
            if properties.iter().any(|given| given.name == property.name) {
                return Err(syn::Error::new(
                    span,
                    format!(
                        "the property `{}` is given twice: a property is read once, and what \
                         it may hold is one union",
                        property.name
                    ),
                ));
            }
            properties.push(property);
            if content.is_empty() {
                break;
            }
            if content.parse::<Token![,]>().is_err() && content.parse::<Token![;]>().is_err() {
                return Err(error_at(&content, "expected `,` or `;`"));
            }
        }
    }

    if input.peek(Token![&]) {
        return Err(error_at(
            input,
            "the only intersection supported is a class and then an object type, \
             `Class & { .. }`",
        ));
    }
    if input.peek(syn::token::Bracket) {
        return Err(error_at(
            input,
            "an array type is not supported here: an alternative is a JS class, \
             an object type, or both as `Class & { .. }`",
        ));
    }

    Ok(ast::TypeTestAlternative { class, properties })
}

/// What a word alone is the name of in TypeScript other than a class, where
/// a word that this crate keeps from being a class is `Reserved`.
fn type_test_word(word: &str) -> Option<TypeTestWord> {
    Some(match word {
        "any" | "unknown" => TypeTestWord::Any,
        "string" => TypeTestWord::Member(ast::TypeTestMember::String),
        "number" => TypeTestWord::Member(ast::TypeTestMember::Number),
        "boolean" => TypeTestWord::Member(ast::TypeTestMember::Boolean),
        "bigint" => TypeTestWord::Member(ast::TypeTestMember::BigInt),
        "null" => TypeTestWord::Member(ast::TypeTestMember::Literal(ast::TypeTestValue::Null)),
        "true" => {
            TypeTestWord::Member(ast::TypeTestMember::Literal(ast::TypeTestValue::Bool(true)))
        }
        "false" => TypeTestWord::Member(ast::TypeTestMember::Literal(ast::TypeTestValue::Bool(
            false,
        ))),
        "object" | "function" | "symbol" | "undefined" | "never" | "void" => TypeTestWord::Reserved,
        _ => return None,
    })
}

enum TypeTestWord {
    Any,
    Member(ast::TypeTestMember),
    Reserved,
}

/// Parses a word of a test, which is written as TypeScript has it, where
/// `expected` is the error of there being none.
fn parse_type_test_word(input: ParseStream, expected: &str) -> SynResult<String> {
    let ident = input
        .step(|cursor| cursor.ident().ok_or_else(|| cursor.error("")))
        .map_err(|e| syn::Error::new(e.span(), expected))?;
    let word = ident.to_string();
    if let Some(name) = word.strip_prefix("r#") {
        let msg = format!("`{word}` is written `{name}` in a test, as it is in TypeScript");
        return Err(syn::Error::new(ident.span(), msg));
    }
    Ok(word)
}

/// Parses a string of a test, which is written as TypeScript has it.
fn parse_type_test_string(input: ParseStream) -> SynResult<String> {
    let str = input.parse::<syn::LitStr>()?;
    if !str.token().to_string().starts_with('"') || !str.suffix().is_empty() {
        return Err(syn::Error::new(
            str.span(),
            "a string in a test is written `\"..\"`, as it is in TypeScript",
        ));
    }
    Ok(str.value())
}

/// Parses a class, which is the Rust path of an imported type: `Foo`,
/// `js_sys::Date`. Its type arguments are of no class. `expected` is the
/// error of there being no path.
fn parse_type_test_class(input: ParseStream, expected: &str) -> SynResult<ast::TypeTestClass> {
    if !peek_type_test_class(input) {
        return Err(error_at(input, expected));
    }
    let path = input.parse::<syn::Path>()?;
    if input.peek(Token![.]) {
        return Err(error_at(
            input,
            "a class is the Rust path of an imported type, `a::B`, and not its name in JS",
        ));
    }
    if let Some(word) = path.get_ident().map(|ident| ident.to_string()) {
        if type_test_word(&word).is_some() {
            let msg = format!(
                "`{word}` is not a class: an imported type of that name \
                 is written as a path, such as `self::{word}`"
            );
            return Err(syn::Error::new(path.span(), msg));
        }
    }
    Ok(ast::TypeTestClass(path))
}

fn parse_type_test_property(input: ParseStream) -> SynResult<ast::TypeTestProperty> {
    const EXPECTED: &str = "expected a property, `name: type`";

    let name = if input.peek(syn::LitStr) {
        parse_type_test_string(input)?
    } else {
        let span = input.span();
        let name = parse_type_test_word(input, EXPECTED)?;
        let named = input.is_empty()
            || input.peek(Token![?])
            || input.peek(Token![:])
            || input.peek(Token![,])
            || input.peek(Token![;]);
        if name == "readonly" && !named {
            return Err(syn::Error::new(
                span,
                "`readonly` is not supported: write the property alone",
            ));
        }
        name
    };
    if input.peek(Token![?]) {
        return Err(error_at(
            input,
            "a property that may be absent, `name?: type`, is not supported",
        ));
    }
    // A name alone is `name: any`, as an unannotated property is in
    // TypeScript.
    if input.is_empty() || input.peek(Token![,]) || input.peek(Token![;]) {
        let members = vec![ast::TypeTestMember::Any];
        return Ok(ast::TypeTestProperty { name, members });
    }
    if !input.peek(Token![:]) || input.peek(Token![::]) {
        return Err(error_at(
            input,
            "expected `: type`, `,` or `;` after the name of a property",
        ));
    }
    input.parse::<Token![:]>()?;

    let mut members = Vec::new();
    let mut any = None;
    loop {
        let span = input.span();
        let member = parse_type_test_member(input)?;
        if matches!(member, ast::TypeTestMember::Any) {
            any = any.or(Some(span));
        }
        members.push(member);
        if input.peek(Token![|]) && !input.peek(Token![||]) && !input.peek(Token![|=]) {
            input.parse::<Token![|]>()?;
        } else {
            break;
        }
    }
    if let Some(any) = any.filter(|_| members.len() > 1) {
        return Err(syn::Error::new(
            any,
            "`any` and `unknown` are every value, so the rest of a union with one \
             tests nothing: write `any` alone",
        ));
    }
    Ok(ast::TypeTestProperty { name, members })
}

/// Parses one member of the type of a property: a literal, one of the words
/// for what JS has no class for, an array, and otherwise a class.
fn parse_type_test_member(input: ParseStream) -> SynResult<ast::TypeTestMember> {
    const EXPECTED: &str = "expected the type of a property: a literal, `any`, `string`, \
                            `number`, `boolean`, `bigint`, `any[]` or a JS class";
    const ARRAY: &str = "what an array holds is not tested: an array is `any[]` or `unknown[]`";

    if input.peek(syn::token::Brace) {
        return Err(error_at(
            input,
            "an object type as the type of a property is not supported: \
             a test goes one level deep, and `name: any` tests that the property is there",
        ));
    }
    if input.peek(syn::token::Bracket) {
        return Err(error_at(
            input,
            "a tuple type is not supported: an array is `any[]` or `unknown[]`",
        ));
    }
    if input.peek(syn::token::Paren) {
        return Err(error_at(
            input,
            "parentheses are not supported: the type of a property is a union of \
             literals, `any`, `string`, `number`, `boolean`, `bigint`, `any[]` and JS classes",
        ));
    }

    let span = input.span();
    let ahead = input.fork();
    // A word of TypeScript is one alone: what goes on as a path, or has type
    // arguments, is a class, and so is a path of JS, for its error.
    let word = match ahead.parse() {
        Ok(AnyIdent(_))
            if ahead.peek(Token![::]) || ahead.peek(Token![<]) || ahead.peek(Token![.]) =>
        {
            None
        }
        Ok(AnyIdent(ident)) if ident == "readonly" && !type_test_type_ends(&ahead) => {
            return Err(syn::Error::new(
                span,
                "`readonly` is not supported: an array is `any[]` or `unknown[]`",
            ));
        }
        Ok(AnyIdent(ident)) => {
            let word = ident.to_string();
            type_test_word(&word).map(|found| (word, found))
        }
        Err(_) => None,
    };
    let member = match word {
        Some((word, TypeTestWord::Any)) => {
            input.parse::<AnyIdent>()?;
            if input.peek(syn::token::Bracket) {
                let content;
                let bracket = syn::bracketed!(content in input);
                if !content.is_empty() {
                    let msg = format!("expected `{word}[]`, an array");
                    return Err(syn::Error::new(bracket.span.join(), msg));
                }
                ast::TypeTestMember::Array
            } else {
                ast::TypeTestMember::Any
            }
        }
        Some((_, TypeTestWord::Member(member))) => {
            input.parse::<AnyIdent>()?;
            member
        }
        Some((word, TypeTestWord::Reserved)) => {
            let msg = format!(
                "`{word}` is not a type that `is_type_of` can test: an imported type \
                 of that name is written as a path, such as `self::{word}`"
            );
            return Err(syn::Error::new(span, msg));
        }
        // `true` and `false` are literals to `syn`, and here words that
        // start no path.
        None if input.cursor().ident().is_none()
            && (input.peek(syn::Lit) || input.peek(Token![-])) =>
        {
            ast::TypeTestMember::Literal(parse_type_test_value(input, EXPECTED)?)
        }
        None => ast::TypeTestMember::Class(parse_type_test_class(input, EXPECTED)?),
    };
    if input.peek(syn::token::Bracket) {
        return Err(error_at(input, ARRAY));
    }
    if input.peek(Token![&]) {
        return Err(error_at(
            input,
            "an intersection is not supported in the type of a property",
        ));
    }
    Ok(member)
}

/// Whether the type of a property, or a member of it, ends here.
fn type_test_type_ends(input: ParseStream) -> bool {
    input.is_empty() || input.peek(Token![,]) || input.peek(Token![;]) || input.peek(Token![|])
}

/// Parses a literal that is no word: a string or a number.
fn parse_type_test_value(input: ParseStream, expected: &str) -> SynResult<ast::TypeTestValue> {
    let span = input.span();
    if input.peek(syn::LitStr) {
        return Ok(ast::TypeTestValue::String(parse_type_test_string(input)?));
    }
    let negative = input.parse::<Option<Token![-]>>()?.is_some();
    // `syn` reads a sign as of the literal.
    if negative && input.peek(Token![-]) {
        return Err(syn::Error::new(span, expected));
    }
    let lit = input
        .parse::<syn::Lit>()
        .map_err(|_| syn::Error::new(span, expected))?;
    let (digits, suffix) = match &lit {
        syn::Lit::Int(int) => (int.base10_digits(), int.suffix()),
        syn::Lit::Float(float) => (float.base10_digits(), float.suffix()),
        _ => return Err(syn::Error::new(span, expected)),
    };
    if suffix == "n" {
        return Err(syn::Error::new(
            lit.span(),
            "a bigint is not a literal that `is_type_of` tests: a property is equal to \
             a string, a number, `true`, `false` or `null`, and one that holds any bigint \
             is `name: bigint`",
        ));
    }
    if !suffix.is_empty() {
        return Err(syn::Error::new(
            lit.span(),
            "a number a property is equal to has no type suffix",
        ));
    }
    // JS has the one number type, so a literal is the `f64` it reads as there.
    let number = match digits.parse::<f64>() {
        Ok(number) if number.is_finite() => number,
        _ => return Err(syn::Error::new(lit.span(), "expected a finite number")),
    };
    let number = if negative { -number } else { number };
    Ok(ast::TypeTestValue::Number(number.to_string()))
}

/// An error at what is next in `input`, which the end of it is not named in.
fn error_at(input: ParseStream, message: &str) -> syn::Error {
    syn::Error::new(input.span(), message)
}

struct AnyIdent(Ident);

impl Parse for AnyIdent {
    fn parse(input: ParseStream) -> SynResult<Self> {
        input.step(|cursor| match cursor.ident() {
            Some((ident, remaining)) => Ok((AnyIdent(ident), remaining)),
            None => Err(cursor.error("expected an identifier")),
        })
    }
}

/// Conversion trait with context.
///
/// Used to convert syn tokens into an AST, that we can then use to generate glue code. The context
/// (`Ctx`) is used to pass in the attributes from the `#[wasm_bindgen]`, if needed.
pub(crate) trait ConvertToAst<Ctx> {
    /// What we are converting to.
    type Target;
    /// Convert into our target.
    ///
    /// Since this is used in a procedural macro, use panic to fail.
    fn convert(self, context: Ctx) -> Result<Self::Target, Diagnostic>;
}

impl ConvertToAst<&ast::Program> for &mut syn::ItemStruct {
    type Target = ast::Struct;

    fn convert(self, program: &ast::Program) -> Result<Self::Target, Diagnostic> {
        if !self.generics.params.is_empty() {
            bail_span!(
                self.generics,
                "structs with #[wasm_bindgen] cannot have lifetime or \
                 type parameters currently"
            );
        }
        let attrs = BindgenAttrs::find(&mut self.attrs)?;

        // the `wasm_bindgen` option has been used before
        let _ = attrs.wasm_bindgen();

        // Collect any `extends = Path` attributes on the struct. For Rust
        // exports we only support a single parent in this first pass, and
        // we reject self-extends (`extends = Foo` on `struct Foo`) — the
        // injected `parent: Parent<Foo>` field is infinitely-sized at the
        // type level, and the emitted JS would be `class Foo extends Foo`
        // which fails at module load with a TDZ ReferenceError.
        let mut extends: Option<syn::Path> = None;
        for (used, attr) in attrs.attrs.iter() {
            if let BindgenAttr::Extends(span, path) = attr {
                if extends.is_some() {
                    return Err(Diagnostic::span_error(
                        *span,
                        "`extends` may only be specified once on an exported struct",
                    ));
                }
                if path.is_ident(&self.ident) || path.is_ident("Self") {
                    return Err(Diagnostic::span_error(
                        *span,
                        "`extends = Self` (or naming the same struct) is not allowed; \
                         a class cannot inherit from itself",
                    ));
                }
                extends = Some(path.clone());
                used.set(true);
            }
        }

        // `extends_js_class` declares the parent's JS-side `js_name`.
        // Required when the parent struct uses `js_name`; defaults to the
        // last segment of the `extends` Rust path (matching the no-rename
        // case). `extends_js_namespace` is the analogue for the parent's
        // `js_namespace`. Both are validated against the registered parent
        // struct's actual identity post-link in cli-support.
        let extends_js_class: Option<String> = attrs
            .extends_js_class()
            .map(|(s, _)| s.to_string())
            .or_else(|| {
                extends
                    .as_ref()
                    .and_then(|p| p.segments.last().map(|seg| seg.ident.unraw().to_string()))
            });
        let extends_js_namespace: Option<Vec<String>> =
            attrs.extends_js_namespace().map(|(ns, _)| ns.0);
        if extends_js_class.is_some() && extends.is_none() {
            return Err(Diagnostic::span_error(
                self.ident.span(),
                "`extends_js_class` requires `extends = ...` to be set too \
                 (extends_js_class declares the parent's JS identity; \
                 extends declares the parent's Rust type)",
            ));
        }
        if extends_js_namespace.is_some() && extends.is_none() {
            return Err(Diagnostic::span_error(
                self.ident.span(),
                "`extends_js_namespace` requires `extends = ...` to be set too \
                 (extends_js_namespace declares the parent's JS namespace; \
                 extends declares the parent's Rust type)",
            ));
        }

        let mut fields = Vec::new();
        let js_name = attrs
            .js_name_no_symbol("structs with #[wasm_bindgen]")?
            .map(|s| s.to_string())
            .unwrap_or(self.ident.unraw().to_string());
        if is_js_keyword(&js_name) && js_name != "default" {
            bail_span!(
                self.ident,
                "struct cannot use the JS keyword `{}` as its name",
                js_name
            );
        }

        let is_inspectable = attrs.inspectable().is_some();
        let reinit = match attrs.reinit() {
            Some(("reconstruct", _)) => Some(ast::Reinit::Reconstruct),
            Some((other, span)) => {
                return Err(Diagnostic::span_error(
                    span,
                    format!(
                        "unknown `reinit` policy `{other}`; the only supported value is \
                         `reinit = \"reconstruct\"`"
                    ),
                ));
            }
            None => None,
        };
        let getter_with_clone = attrs.getter_with_clone();
        let js_namespace = attrs.js_namespace().map(|(ns, _)| ns.0);
        let qualified_name = wasm_bindgen_shared::qualified_name(js_namespace.as_deref(), &js_name);
        let mut parent_count = 0usize;
        for (i, field) in self.fields.iter_mut().enumerate() {
            let field_attrs = BindgenAttrs::find(&mut field.attrs)?;
            // The parent field is identified purely by its type being
            // `Parent<T>` — no dedicated attribute is required. The inner
            // `T` is verified by the Rust type checker when the upcast
            // helper is compiled.
            let is_parent = is_parent_wrapper_type(&field.ty);
            if is_parent {
                parent_count += 1;
            }

            let is_public = matches!(field.vis, syn::Visibility::Public(..));
            if !is_public && !is_parent {
                field_attrs.check_used();
                continue;
            }

            let (js_field_name, member) = match &field.ident {
                Some(ident) => (ident.unraw().to_string(), syn::Member::Named(ident.clone())),
                None => (i.to_string(), syn::Member::Unnamed(i.into())),
            };

            if field_attrs.skip().is_some() && !is_parent {
                field_attrs.check_used();
                continue;
            }

            let js_field_name = match field_attrs.js_name() {
                Some((name, _)) => name.to_string(),
                None => js_field_name,
            };

            let comments = extract_doc_comments(&field.attrs);
            let getter = wasm_bindgen_shared::struct_field_get(&qualified_name, &js_field_name);
            let setter = wasm_bindgen_shared::struct_field_set(&qualified_name, &js_field_name);

            fields.push(ast::StructField {
                rust_name: member,
                js_name: js_field_name,
                struct_name: self.ident.clone(),
                readonly: field_attrs.readonly().is_some(),
                ty: field.ty.clone(),
                getter: Ident::new(&getter, Span::call_site()),
                setter: Ident::new(&setter, Span::call_site()),
                comments,
                generate_typescript: field_attrs.skip_typescript().is_none(),
                generate_jsdoc: field_attrs.skip_jsdoc().is_none(),
                getter_with_clone: field_attrs
                    .getter_with_clone()
                    .or(getter_with_clone)
                    .copied(),
                is_parent,
                wasm_bindgen: program.wasm_bindgen.clone(),
            });
            field_attrs.check_used();
        }

        // The `parent: Parent<T>` field is injected by `inject_parent_field`
        // before the struct reaches this point, so a struct with `extends`
        // should always have exactly one `Parent<T>` field. A struct without
        // `extends` can never have one — `inject_parent_field` rejects
        // user-declared `Parent<T>` fields.
        match (&extends, parent_count) {
            (Some(_), 1) => {}
            (None, 0) => {}
            _ => {
                return Err(Diagnostic::span_error(
                    self.ident.span(),
                    "internal error: inconsistent Parent<T> field state; \
                     this should have been caught by inject_parent_field",
                ));
            }
        }

        let generate_typescript = attrs.skip_typescript().is_none();
        let private = attrs.private().is_some();
        let comments: Vec<String> = extract_doc_comments(&self.attrs);
        attrs.check_used();
        Ok(ast::Struct {
            rust_name: self.ident.clone(),
            js_name,
            qualified_name,
            fields,
            comments,
            is_inspectable,
            generate_typescript,
            private,
            js_namespace,
            extends,
            extends_js_class,
            extends_js_namespace,
            reinit,
            wasm_bindgen: program.wasm_bindgen.clone(),
        })
    }
}

fn get_ty(mut ty: &syn::Type) -> &syn::Type {
    while let syn::Type::Group(g) = ty {
        ty = &g.elem;
    }

    ty
}

/// Injects a hidden `parent: <wasm_bindgen>::Parent<ParentType>` field into
/// a struct that declares `#[wasm_bindgen(extends = ParentType)]`, and
/// rejects any user-declared `Parent<T>` field on any struct — the macro
/// owns that field.
///
/// Called from the macro entry point before the struct tokens are re-emitted,
/// so downstream type-checking sees the injected field.
pub fn inject_parent_field(
    s: &mut syn::ItemStruct,
    extends_path: Option<&syn::Path>,
    wasm_bindgen: &syn::Path,
) -> Result<(), Diagnostic> {
    for field in s.fields.iter() {
        if is_parent_wrapper_type(&field.ty) {
            let path_str = path_to_string(field_type_path(&field.ty));
            let msg = if extends_path.is_some() {
                format!(
                    "do not declare a `{path_str}` field; the \
                     `#[wasm_bindgen(extends = ...)]` macro injects \
                     `parent: wasm_bindgen::Parent<...>` automatically"
                )
            } else {
                format!(
                    "`{path_str}` looks like `wasm_bindgen::Parent<T>`, \
                     which is reserved for the \
                     `#[wasm_bindgen(extends = ...)]` macro. If you intended \
                     a different `Parent` type, qualify it (e.g. \
                     `my_crate::tree::Parent`) so this check skips it."
                )
            };
            bail_span!(&field.ty, "{}", msg);
        }
    }

    let Some(parent_path) = extends_path else {
        return Ok(());
    };

    for field in s.fields.iter() {
        if let Some(ident) = &field.ident {
            if ident == "parent" {
                bail_span!(
                    ident,
                    "struct with `#[wasm_bindgen(extends = ...)]` cannot \
                     have a field named `parent`; the macro injects one"
                );
            }
        }
    }

    let injected: syn::Field = syn::parse_quote! {
        parent: #wasm_bindgen::Parent<#parent_path>
    };

    match &mut s.fields {
        syn::Fields::Named(named) => {
            named.named.insert(0, injected);
        }
        syn::Fields::Unit => {
            let mut named = syn::FieldsNamed {
                brace_token: Default::default(),
                named: syn::punctuated::Punctuated::new(),
            };
            named.named.push(injected);
            s.fields = syn::Fields::Named(named);
            s.semi_token = None;
        }
        syn::Fields::Unnamed(_) => {
            bail_span!(
                &s.ident,
                "tuple structs cannot use `#[wasm_bindgen(extends = ...)]`; \
                 use a named-field struct"
            );
        }
    }

    Ok(())
}

/// Returns true if `ty` looks like `wasm_bindgen::Parent<T>`. We can't
/// fully resolve paths at macro-expansion time, so we accept a small set
/// of unambiguous spellings that name `wasm_bindgen::Parent`:
///
/// * `Parent<T>` — the unqualified form (assumes the user has imported it,
///   or hasn't defined a different type with the same name in scope).
/// * `wasm_bindgen::Parent<T>` and `::wasm_bindgen::Parent<T>` — the
///   canonical fully-qualified spellings.
/// * `crate::Parent<T>` — re-export from the crate root, plausible only
///   in user crates that re-export `wasm_bindgen::Parent`.
///
/// This is intentionally conservative: a user with their own
/// `my_crate::tree::Parent<T>` field is left alone.
fn is_parent_wrapper_type(ty: &syn::Type) -> bool {
    let path = match field_type_path(ty) {
        Some(p) => p,
        None => return false,
    };
    let last = match path.segments.last() {
        Some(seg) => seg,
        None => return false,
    };
    if last.ident != "Parent" {
        return false;
    }
    let one_type_arg = match &last.arguments {
        syn::PathArguments::AngleBracketed(args) => {
            args.args
                .iter()
                .filter(|a| matches!(a, syn::GenericArgument::Type(_)))
                .count()
                == 1
        }
        _ => false,
    };
    if !one_type_arg {
        return false;
    }
    // Match only the unambiguous spellings that name wasm_bindgen::Parent.
    let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    let leading_colon = path.leading_colon.is_some();
    match (leading_colon, segs.as_slice()) {
        (false, [only]) if only == "Parent" => true,
        (false, [first, last]) if first == "wasm_bindgen" && last == "Parent" => true,
        (true, [first, last]) if first == "wasm_bindgen" && last == "Parent" => true,
        (false, [first, last]) if first == "crate" && last == "Parent" => true,
        _ => false,
    }
}

/// Extract the path of a `Type::Path`, peeling off any leading groups.
fn field_type_path(ty: &syn::Type) -> Option<&syn::Path> {
    match get_ty(ty) {
        syn::Type::Path(p) => Some(&p.path),
        _ => None,
    }
}

/// Stringify a path's segment idents (without generic args) for diagnostics.
fn path_to_string(path: Option<&syn::Path>) -> String {
    let Some(path) = path else {
        return String::from("<unknown>");
    };
    let mut out = String::new();
    if path.leading_colon.is_some() {
        out.push_str("::");
    }
    let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    out.push_str(&segs.join("::"));
    out
}

fn get_expr(mut expr: &syn::Expr) -> &syn::Expr {
    while let syn::Expr::Group(g) = expr {
        expr = &g.expr;
    }

    expr
}

impl<'a>
    ConvertToAst<(
        &ast::Program,
        BindgenAttrs,
        &'a Option<ast::ImportModule>,
        SeqValues,
        bool,
        &'a mut Option<Vec<String>>,
        &'a BlockTypes,
    )> for syn::ForeignItemFn
{
    type Target = ast::ImportKind;

    fn convert(
        mut self,
        (
            program,
            opts,
            module,
            block_seq_values,
            block_generic_per_mono,
            js_namespace,
            block_types,
        ): (
            &ast::Program,
            BindgenAttrs,
            &'a Option<ast::ImportModule>,
            SeqValues,
            bool,
            &'a mut Option<Vec<String>>,
            &'a BlockTypes,
        ),
    ) -> Result<Self::Target, Diagnostic> {
        // `experimental_generic_mono` is inherited from the enclosing
        // `extern "C"` block, optionally OR'd with a fn-level attribute.
        //
        // A block-level flag applies only to the functions it *can* apply to:
        // the per-monomorphisation path needs at least one type parameter, so a
        // non-generic function in the block silently keeps the ordinary
        // single-shim path. This mirrors the slice-mode attributes, which are
        // likewise a no-op on an argument that isn't slice-shaped, and it means
        // a block can mix generic and non-generic imports without having to be
        // split up.
        //
        // Writing the attribute *on* a non-generic function is still an error
        // (raised in codegen): there the user named a specific function and the
        // request cannot be honoured, so silence would hide a real mistake.
        let fn_generic_per_mono = opts.experimental_generic_mono().is_some();
        // A named type parameter isn't the only way a signature is generic:
        // argument-position `impl Trait` desugars to an anonymous one that
        // never appears in `self.sig.generics`, so it has to be checked for
        // separately, or a bare-`impl Trait` function would look non-generic
        // to the block-level flag above (despite `experimental_generic_mono` fully
        // supporting it; see `codegen::try_to_tokens_generic`).
        let is_generic = self.sig.generics.type_params().next().is_some()
            || self.sig.inputs.iter().any(|arg| match arg {
                syn::FnArg::Typed(pat_type) => crate::generics::has_impl_trait(&pat_type.ty),
                syn::FnArg::Receiver(_) => false,
            });
        let generic_per_mono = fn_generic_per_mono || (block_generic_per_mono && is_generic);

        // `slice = ..` and `vec = ..` are each inherited from the enclosing
        // `extern "C"` block, overridden by a fn-level attribute, and then by a
        // per-arg one.
        let mut inherited = seq_values(&opts)?;
        for (value, block) in inherited.iter_mut().zip(block_seq_values) {
            *value = value.or(block);
        }
        let args_attrs = extract_args_attrs(&mut self.sig, Some(inherited))?;
        let (mut wasm, _) = function_from_decl(
            &self.sig.ident,
            &opts,
            self.sig.clone(),
            self.attrs.clone(),
            self.vis.clone(),
            FunctionPosition::Extern,
            Some(args_attrs),
        )?;
        let catch = opts.catch().is_some();
        let variadic = opts.variadic().is_some();
        let catch_rejects = catch
            && wasm
                .ret
                .as_ref()
                .is_some_and(|ret| last_segment_is(&ret.r#type, "Promise"));
        let js_ret = if catch && !catch_rejects {
            // TODO: this assumes a whole bunch:
            //
            // * The outer type is actually a `Result`
            // * The error type is a `JsValue`
            // * The actual type is the first type parameter
            //
            // should probably fix this one day...
            extract_first_ty_param(wasm.ret.as_ref().map(|ret| &ret.r#type))?
        } else {
            wasm.ret.as_ref().map(|ret| ret.r#type.clone())
        };

        let operation_kind = operation_kind(&opts);

        let kind = if opts.method().is_some() {
            let class = wasm.arguments.first().ok_or_else(|| {
                err_span!(self, "imported methods must have at least one argument")
            })?;
            let class = match get_ty(&class.pat_type.ty) {
                syn::Type::Reference(syn::TypeReference {
                    mutability: None,
                    elem,
                    ..
                }) => &**elem,
                _ => bail_span!(
                    class.pat_type.ty,
                    "first argument of method must be a shared reference"
                ),
            };
            let class_ty = get_ty(class);
            let js_class = opts.js_class().map(|p| p.0.to_string());
            let kind = ast::MethodKind::Operation(ast::Operation {
                is_static: false,
                kind: operation_kind,
            });

            let class_name = match class_ty {
                syn::Type::Path(syn::TypePath {
                    attrs: _,
                    qself: None,
                    ref path,
                }) => path,
                _ => bail_span!(class_ty, "first argument of method must be a path"),
            };

            let class_name_str = match js_class {
                Some(class) => class,
                None => match block_type_class(block_types, class_name, js_namespace) {
                    Some(class) => class,
                    None => extract_path_ident(class_name, true)?.unraw().to_string(),
                },
            };

            ast::ImportFunctionKind::Method {
                class: class_name_str,
                ty: class_ty.clone(),
                kind,
            }
        } else if let Some(cls) = opts.static_method_of() {
            if cls.qself.is_some() {
                bail_span!(
                    cls,
                    "static_method_of does not support qualified-self projections"
                );
            }
            let class = match opts.js_class() {
                Some(class) => class.0.into(),
                None => block_type_class(block_types, &cls.path, js_namespace)
                    .unwrap_or_else(|| cls.path.segments.last().unwrap().ident.unraw().to_string()),
            };

            let ty = syn::Type::Path(cls.clone());

            let kind = ast::MethodKind::Operation(ast::Operation {
                is_static: true,
                kind: operation_kind,
            });

            ast::ImportFunctionKind::Method { class, ty, kind }
        } else if opts.constructor().is_some() {
            warn_accessor_on_constructor(&opts);
            let class = match js_ret {
                Some(ref ty) => ty,
                _ => bail_span!(self, "constructor returns must be bare types"),
            };
            let class_name = match get_ty(class) {
                syn::Type::Path(syn::TypePath {
                    attrs: _,
                    qself: None,
                    ref path,
                }) => path,
                _ => bail_span!(self, "return value of constructor must be a bare path"),
            };
            let class_ident = extract_path_ident(class_name, true)?;
            let class_name = match opts.js_class() {
                Some(class) => class.0.into(),
                None => block_type_class(block_types, class_name, js_namespace)
                    .unwrap_or_else(|| class_ident.unraw().to_string()),
            };

            ast::ImportFunctionKind::Method {
                class: class_name,
                ty: class.clone(),
                kind: ast::MethodKind::Constructor,
            }
        } else {
            let accessor = match operation_kind {
                ast::OperationKind::Getter(name) => Some(ast::Accessor::Getter(match name {
                    Some(name) => name,
                    None => wasm.infer_getter_property().to_string(),
                })),
                ast::OperationKind::Setter(name) => Some(ast::Accessor::Setter(match name {
                    Some(name) => name,
                    None => wasm.infer_setter_property()?,
                })),
                _ => None,
            };
            match accessor {
                Some(accessor) => {
                    validate_accessor(
                        &accessor,
                        &opts,
                        &self.sig,
                        js_ret.as_ref(),
                        module.is_some(),
                        js_namespace.is_some(),
                    )?;
                    ast::ImportFunctionKind::Accessor(accessor)
                }
                None => ast::ImportFunctionKind::Normal,
            }
        };

        // Validate that reexport is not used on methods/constructors/static methods
        if opts.reexport().is_some() && matches!(kind, ast::ImportFunctionKind::Method { .. }) {
            return Err(Diagnostic::span_error(
                self.sig.ident.span(),
                "`reexport` cannot be used on methods, constructors, or static methods. \
                Use `reexport` on the type import instead.",
            ));
        }

        let assert_no_shim = opts.assert_no_shim();
        // Both of the following are rejected here rather than in cli-support so
        // the diagnostic points at the declaration instead of surfacing after a
        // successful compile with no span to blame.
        if generic_per_mono {
            // Per-monomorphisation codegen manufactures one shim per concrete
            // instantiation, so "has no shim" can never hold.
            if let Some(span) = assert_no_shim {
                return Err(Diagnostic::span_error(
                    *span,
                    "`assert_no_shim` cannot be used with `experimental_generic_mono`, which always \
                     generates one shim per monomorphisation",
                ));
            }
            // The generic-import binding metadata (`GenericImportMeta`) does not
            // carry `suspending`, so a suspending per-mono import would silently
            // lose its JSPI treatment.
            if let Some(span) = opts.suspending() {
                return Err(Diagnostic::span_error(
                    *span,
                    "`suspending` cannot be used with `experimental_generic_mono`; use the \
                     type-erasure generic path for suspending imports",
                ));
            }
            // Reexport names a single descriptor shim, and a per-monomorphisation
            // import has no single shim to name.
            if opts.reexport().is_some() {
                return Err(Diagnostic::span_error(
                    self.sig.ident.span(),
                    "`reexport` cannot be used with `experimental_generic_mono`, because one binding is \
                     manufactured per monomorphisation and there is no single shim to reexport; \
                     remove the reexport or use the type-erasure generic path",
                ));
            }
        }

        let shim = {
            let ns = match kind {
                ast::ImportFunctionKind::Accessor(_) | ast::ImportFunctionKind::Normal => (0, "n"),
                ast::ImportFunctionKind::Method { ref class, .. } => (1, &class[..]),
            };
            // Include cfg attributes in the hash so that functions with different
            // cfg gates get different shim names, even if their signatures are identical.
            let cfg_attrs: String = crate::cfg_gate_attrs(&self.attrs)
                .iter()
                .map(|attr| attr.to_token_stream().to_string())
                .collect();
            let data = (
                ns,
                self.sig.to_token_stream().to_string(),
                module,
                cfg_attrs,
            );
            let name = wasm
                .name
                .chars()
                .filter(|&c| c.is_ascii_alphanumeric() || c == '_')
                .collect::<String>();
            let call_style = ImportCallStyle {
                catch,
                variadic,
                r#final: opts.r#final().is_some(),
                suspending: opts.suspending().is_some(),
                generic_per_mono,
                method_kind: match &kind {
                    ast::ImportFunctionKind::Method {
                        kind:
                            ast::MethodKind::Operation(ast::Operation {
                                is_static: false,
                                kind: ast::OperationKind::Regular,
                            }),
                        ..
                    }
                    | ast::ImportFunctionKind::Accessor(_)
                    | ast::ImportFunctionKind::Normal => None,
                    ast::ImportFunctionKind::Method { kind, .. } => Some(kind),
                },
                accessor: match &kind {
                    ast::ImportFunctionKind::Accessor(accessor) => Some(accessor),
                    _ => None,
                },
                slice_to_array: wasm
                    .arguments
                    .iter()
                    .enumerate()
                    .filter(|(_, arg)| {
                        (arg.seq_modes.iter()).any(|m| m.value == ast::SeqValue::SliceToArray)
                    })
                    .map(|(i, _)| i)
                    .collect(),
                seq_modes: wasm
                    .arguments
                    .iter()
                    .enumerate()
                    .flat_map(|(i, arg)| {
                        (arg.seq_modes.iter())
                            .filter(|m| m.value != ast::SeqValue::SliceToArray)
                            .map(move |m| (i, *m))
                    })
                    .collect(),
                js_name: (name != wasm.name).then_some(&wasm.name),
            };
            // Imports with the same shim name share one binding, so everything
            // that changes the JS a binding calls, or how it calls it, is part
            // of the hash. The resolved `js_namespace` (item-level, or
            // inherited from the enclosing `extern "C"` block), the `inline_js`
            // snippet (see `inline_js_snippet`) and the call style are only
            // hashed when present, so that imports without them keep their
            // names.
            let hash = match (
                js_namespace.as_deref(),
                inline_js_snippet(program, module),
                (!call_style.is_plain()).then_some(call_style),
            ) {
                (None, None, None) => ShortHash(data).to_string(),
                (Some(ns), None, None) => ShortHash((data, ns)).to_string(),
                (ns, snippet, call_style) => ShortHash((data, ns, snippet, call_style)).to_string(),
            };
            format!("__wbg_{name}_{hash}")
        };
        if let Some(span) = opts.r#final() {
            if opts.structural().is_some() {
                let msg = "cannot specify both `structural` and `final`";
                return Err(Diagnostic::span_error(*span, msg));
            }
        }
        let assert_no_shim = assert_no_shim.is_some();
        let suspending = opts.suspending().is_some();
        if suspending && wasm.r#async {
            if let Some(span) = opts.suspending() {
                return Err(Diagnostic::span_error(
                    *span,
                    "`suspending` cannot be combined with `async`: a suspending \
                     import returns the settled value directly, so declare a \
                     plain `fn` with the resolved type as its return type",
                ));
            }
        }
        if wasm.jspi {
            if let Some(span) = opts.jspi() {
                return Err(Diagnostic::span_error(
                    *span,
                    "`jspi` can only be used on exported functions, not imports",
                ));
            }
        }

        let mut doc_comment = String::new();
        // Extract the doc comments from our list of attributes.
        wasm.rust_attrs.retain(|attr| {
            /// Returns the contents of the passed `#[doc = "..."]` attribute,
            /// or `None` if it isn't one.
            fn get_docs(attr: &syn::Attribute) -> Option<String> {
                if attr.path().is_ident("doc") {
                    if let syn::Meta::NameValue(syn::MetaNameValue {
                        value:
                            syn::Expr::Lit(syn::ExprLit {
                                lit: Lit::Str(str), ..
                            }),
                        ..
                    }) = &attr.meta
                    {
                        Some(str.value())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }

            if let Some(docs) = get_docs(attr) {
                if !doc_comment.is_empty() {
                    // Add newlines between the doc comments
                    doc_comment.push('\n');
                }
                // Add this doc comment to the complete docs
                doc_comment.push_str(&docs);

                // Remove it from the list of regular attributes
                false
            } else {
                true
            }
        });

        validate_generics(&self.sig.generics, generic_per_mono)?;

        let ret = ast::ImportKind::Function(ast::ImportFunction {
            function: wasm,
            assert_no_shim,
            suspending,
            kind,
            js_ret,
            catch,
            catch_rejects,
            variadic,
            structural: opts.structural().is_some() || opts.r#final().is_none(),
            rust_name: self.sig.ident,
            shim: Ident::new(&shim, Span::call_site()),
            doc_comment,
            wasm_bindgen: program.wasm_bindgen.clone(),
            wasm_bindgen_futures: program.wasm_bindgen_futures.clone(),
            js_sys: program.js_sys.clone(),
            generics: self.sig.generics,
            generic_per_mono,
        });
        opts.check_used();

        Ok(ret)
    }
}

impl<'a>
    ConvertToAst<(
        &ast::Program,
        BindgenAttrs,
        &'a Option<ast::ImportModule>,
        Option<&'a [String]>,
    )> for syn::ForeignItemType
{
    type Target = ast::ImportKind;

    fn convert(
        self,
        (program, attrs, module, js_namespace): (
            &ast::Program,
            BindgenAttrs,
            &'a Option<ast::ImportModule>,
            Option<&'a [String]>,
        ),
    ) -> Result<Self::Target, Diagnostic> {
        let js_name = attrs
            .js_name_no_symbol("extern types with #[wasm_bindgen]")?
            .map_or_else(|| self.ident.unraw().to_string(), |s| s.to_string());
        let typescript_type = attrs.typescript_type().map(|s| s.0.to_string());
        let is_type_of = attrs.is_type_of().cloned();
        let unraw_ident = self.ident.unraw();
        let cfg_attrs: String = crate::cfg_gate_attrs(&self.attrs)
            .iter()
            .map(|attr| attr.to_token_stream().to_string())
            .collect();
        // Everything that selects the JS class is part of the `instanceof`
        // shim's identity, as for imported functions and statics. Unlike
        // those, it is all hashed even when absent: an `instanceof` shim only
        // ends up in the output of code that checks the type, so few names
        // change, and one tuple is easier to keep complete. Vendor prefixes
        // are left out because the CLI applies them to every import of the
        // same JS name anyway.
        let hash = ShortHash((
            &js_name,
            module,
            &unraw_ident,
            js_namespace,
            inline_js_snippet(program, module),
            &cfg_attrs,
        ));
        let shim = format!("__wbg_instanceof_{unraw_ident}_{hash}");
        // A class that a test names is a path, which is hashed as it is
        // written: `codegen::type_test_fn` tells apart the shims of tests
        // that are written the same in two places.
        let is_type_of_shim = match &is_type_of {
            Some(ast::IsTypeOf::Test(test)) => {
                let hash = ShortHash((test, &unraw_ident, &cfg_attrs));
                format!("__wbg_istypeof_{unraw_ident}_{hash}")
            }
            Some(ast::IsTypeOf::Expr(_)) | None => String::new(),
        };
        let mut extends = Vec::new();
        let mut vendor_prefixes = Vec::new();
        let no_deref = attrs.no_deref().is_some();
        let no_upcast = attrs.no_upcast().is_some();
        let no_promising = attrs.no_promising().is_some();
        let no_into_js_generic = attrs.no_into_js_generic().is_some();
        let no_from_js_value = attrs.no_from_js_value().is_some();
        for (used, attr) in attrs.attrs.iter() {
            match attr {
                BindgenAttr::Extends(_, e) => {
                    extends.push(e.clone());
                    used.set(true);
                }
                BindgenAttr::VendorPrefix(_, e) => {
                    vendor_prefixes.push(e.clone());
                    used.set(true);
                }
                _ => {}
            }
        }

        attrs.check_used();
        validate_generics(&self.generics, false)?;

        // Ensure defaults are set for all generic type params on imported class definitions.
        // JsValue as the default default.
        let mut generics = None;
        for (n, param) in self.generics.type_params().enumerate() {
            if param.default.is_none() {
                let generics = generics.get_or_insert_with(|| self.generics.clone());
                let type_param_mut = generics.type_params_mut().nth(n).unwrap();
                type_param_mut.default = Some((Default::default(), syn::parse_quote! { JsValue }));
            }
        }

        // The class that the type is declared as, whatever its own test.
        let (class, class_in_program) =
            encode::imported_class(program, module, js_namespace, &js_name, &vendor_prefixes);

        Ok(ast::ImportKind::Type(ast::ImportType {
            vis: self.vis,
            attrs: self.attrs,
            doc_comment: None,
            instanceof_shim: shim,
            is_type_of,
            is_type_of_shim,
            class,
            class_in_program,
            rust_name: self.ident,
            typescript_type,
            js_name,
            extends,
            vendor_prefixes,
            no_deref,
            no_upcast,
            no_promising,
            no_into_js_generic,
            no_from_js_value,
            wasm_bindgen: program.wasm_bindgen.clone(),
            generics: generics.unwrap_or(self.generics),
        }))
    }
}

impl<'a>
    ConvertToAst<(
        &ast::Program,
        BindgenAttrs,
        &'a Option<ast::ImportModule>,
        Option<&'a [String]>,
    )> for syn::ForeignItemStatic
{
    type Target = ast::ImportKind;

    fn convert(
        self,
        (program, opts, module, js_namespace): (
            &ast::Program,
            BindgenAttrs,
            &'a Option<ast::ImportModule>,
            Option<&'a [String]>,
        ),
    ) -> Result<Self::Target, Diagnostic> {
        if let syn::StaticMutability::Mut(_) = self.mutability {
            bail_span!(self.mutability, "cannot import mutable globals yet")
        }

        if let Some(span) = opts.static_string() {
            return Err(Diagnostic::span_error(
                *span,
                "static strings require a string literal",
            ));
        }

        let default_name = self.ident.unraw().to_string();
        let js_name = opts
            .js_name_no_symbol("statics with #[wasm_bindgen]")?
            .unwrap_or(&default_name)
            .to_string();
        let unraw_ident = self.ident.unraw();
        // As for functions above, the resolved `js_namespace` and the
        // `inline_js` snippet are only hashed when present. A static has no
        // call style: its binding just reads `js_name` from its module and
        // namespace.
        let hash = match (js_namespace, inline_js_snippet(program, module)) {
            (None, None) => ShortHash((&js_name, module, &unraw_ident)).to_string(),
            (Some(ns), None) => ShortHash((&js_name, module, &unraw_ident, ns)).to_string(),
            (ns, Some(snippet)) => {
                ShortHash((&js_name, module, &unraw_ident, ns, snippet)).to_string()
            }
        };
        let shim = format!("__wbg_static_accessor_{unraw_ident}_{hash}");
        let thread_local = opts.get_thread_local()?;

        opts.check_used();
        Ok(ast::ImportKind::Static(ast::ImportStatic {
            ty: *self.ty,
            vis: self.vis,
            rust_name: self.ident.clone(),
            js_name,
            attrs: self.attrs,
            shim: Ident::new(&shim, Span::call_site()),
            wasm_bindgen: program.wasm_bindgen.clone(),
            thread_local,
        }))
    }
}

impl<'a> ConvertToAst<(&ast::Program, BindgenAttrs, &'a Option<ast::ImportModule>)>
    for syn::ItemStatic
{
    type Target = ast::ImportKind;

    fn convert(
        self,
        (program, opts, module): (&ast::Program, BindgenAttrs, &'a Option<ast::ImportModule>),
    ) -> Result<Self::Target, Diagnostic> {
        if let syn::StaticMutability::Mut(_) = self.mutability {
            bail_span!(self.mutability, "cannot import mutable globals yet")
        }

        let string = if let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(string),
            ..
        }) = *self.expr.clone()
        {
            string.value()
        } else {
            bail_span!(
                self.expr,
                "statics with a value can only be string literals"
            )
        };

        if opts.static_string().is_none() {
            bail_span!(
                self,
                "static strings require `#[wasm_bindgen(static_string)]`"
            )
        }

        let thread_local = if let Some(thread_local) = opts.get_thread_local()? {
            thread_local
        } else {
            bail_span!(
                self,
                "static strings require `#[wasm_bindgen(thread_local_v2)]`"
            )
        };

        let unraw_ident = self.ident.unraw();
        // The string itself is what the shim returns, so it is part of the
        // shim's identity.
        let hash = ShortHash((&module, &unraw_ident, &string));
        let shim = format!("__wbg_string_{unraw_ident}_{hash}");
        opts.check_used();
        Ok(ast::ImportKind::String(ast::ImportString {
            ty: *self.ty,
            vis: self.vis,
            rust_name: self.ident.clone(),
            attrs: self.attrs,
            shim: Ident::new(&shim, Span::call_site()),
            wasm_bindgen: program.wasm_bindgen.clone(),
            js_sys: program.js_sys.clone(),
            string,
            thread_local,
        }))
    }
}

impl ConvertToAst<(BindgenAttrs, Vec<FnArgAttrs>)> for syn::ItemFn {
    type Target = ast::Function;

    fn convert(
        self,
        (attrs, args_attrs): (BindgenAttrs, Vec<FnArgAttrs>),
    ) -> Result<Self::Target, Diagnostic> {
        match self.vis {
            syn::Visibility::Public(_) => {}
            _ if attrs.start().is_some() => {}
            _ => bail_span!(self, "can only #[wasm_bindgen] public functions"),
        }
        if self.sig.constness.is_some() {
            bail_span!(
                self.sig.constness,
                "can only #[wasm_bindgen] non-const functions"
            );
        }

        let (mut ret, _) = function_from_decl(
            &self.sig.ident,
            &attrs,
            self.sig.clone(),
            self.attrs,
            self.vis,
            FunctionPosition::Free,
            Some(args_attrs),
        )?;
        attrs.check_used();

        // TODO: Deprecate this for next major
        // Due to legacy behavior, we need to escape all keyword identifiers as
        // `_keyword`, except `default`
        if is_js_keyword(&ret.name) && ret.name != "default" {
            ret.name = format!("_{}", ret.name);
        }

        Ok(ret)
    }
}

/// Returns whether `self` is passed by reference or by value.
fn get_self_method(r: syn::Receiver) -> ast::MethodSelf {
    // The tricky part here is that `r` can have many forms. E.g. `self`,
    // `&self`, `&mut self`, `self: Self`, `self: &Self`, `self: &mut Self`,
    // `self: Box<Self>`, `self: Rc<Self>`, etc. The shorthand forms are
    // covered by `ReceiverKind::Value`/`ReceiverKind::Reference`; for the
    // `self: Ty` forms we check whether the explicit type is a reference.
    match &r.kind {
        syn::ReceiverKind::Reference(_, _, mutability) => {
            if mutability.is_some() {
                ast::MethodSelf::RefMutable
            } else {
                ast::MethodSelf::RefShared
            }
        }
        syn::ReceiverKind::Typed(_, ty) => match &**ty {
            syn::Type::Reference(ty) => {
                if ty.mutability.is_some() {
                    ast::MethodSelf::RefMutable
                } else {
                    ast::MethodSelf::RefShared
                }
            }
            _ => ast::MethodSelf::ByValue,
        },
        _ => ast::MethodSelf::ByValue,
    }
}

enum FunctionPosition<'a> {
    Extern,
    Free,
    Impl { self_ty: &'a Ident },
}

/// Construct a function (and gets the self type if appropriate) for our AST from a syn function.
#[allow(clippy::too_many_arguments)]
fn function_from_decl(
    decl_name: &syn::Ident,
    opts: &BindgenAttrs,
    sig: syn::Signature,
    attrs: Vec<syn::Attribute>,
    vis: syn::Visibility,
    position: FunctionPosition,
    args_attrs: Option<Vec<FnArgAttrs>>,
) -> Result<(ast::Function, Option<ast::MethodSelf>), Diagnostic> {
    if sig.variadic.is_some() {
        bail_span!(sig.variadic, "can't #[wasm_bindgen] variadic functions");
    }

    // For imported functions (Extern position), generics are supported and validated.
    if !matches!(position, FunctionPosition::Extern) && !sig.generics.params.is_empty() {
        bail_span!(
            sig.generics,
            "can't #[wasm_bindgen] functions with lifetime or type parameters"
        );
    }

    let paren_span = sig.paren_token.span.join();
    let syn::Signature { inputs, output, .. } = sig;

    // A helper function to replace `Self` in the function signature of methods.
    // E.g. `fn get(&self) -> Option<Self>` to `fn get(&self) -> Option<MyType>`
    // The following comment explains why this is necessary:
    // https://github.com/wasm-bindgen/wasm-bindgen/issues/3105#issuecomment-1275160744
    let replace_self = |mut t: syn::Type| {
        if let FunctionPosition::Impl { self_ty } = position {
            // This uses a visitor to replace all occurrences of `Self` with
            // the actual type identifier. The visitor guarantees that we find
            // all occurrences of `Self`, even if deeply nested and even if
            // future Rust versions add more places where `Self` can appear.
            struct SelfReplace(Ident);
            impl VisitMut for SelfReplace {
                fn visit_ident_mut(&mut self, i: &mut proc_macro2::Ident) {
                    if i == "Self" {
                        *i = self.0.clone();
                    }
                }
            }

            let mut replace = SelfReplace(self_ty.clone());
            replace.visit_type_mut(&mut t);
        }
        t
    };

    // A helper function to replace argument names that are JS keywords.
    // E.g. this will replace `fn foo(class: u32)` to `fn foo(_class: u32)`
    let replace_colliding_arg = |i: &mut syn::PatType| {
        if let syn::Pat::Ident(ref mut i) = *i.pat {
            let ident = i.ident.unraw().to_string();
            // JS keywords are NEVER allowed as argument names. Since argument
            // names are considered an implementation detail in JS, we can
            // safely rename them to avoid collisions.
            if is_js_keyword(&ident) {
                i.ident = Ident::new(format!("_{ident}").as_str(), i.ident.span());
            }
        }
    };

    let mut method_self = None;
    let mut arguments = Vec::new();
    for arg in inputs.into_iter() {
        match arg {
            syn::FnArg::Typed(mut c) => {
                // typical arguments like foo: u32
                replace_colliding_arg(&mut c);
                *c.ty = replace_self(*c.ty);
                arguments.push(c);
            }
            syn::FnArg::Receiver(r) => {
                // the self argument, so self, &self, &mut self, self: Box<Self>, etc.

                // `self` is only allowed for `fn`s inside an `impl` block.
                match position {
                    FunctionPosition::Free => {
                        bail_span!(
                            r.self_token,
                            "the `self` argument is only allowed for functions in `impl` blocks.\n\n\
                            If the function is already in an `impl` block, did you perhaps forget to add `#[wasm_bindgen]` to the `impl` block?"
                        );
                    }
                    FunctionPosition::Extern => {
                        bail_span!(
                            r.self_token,
                            "the `self` argument is not allowed for `extern` functions.\n\n\
                            Did you perhaps mean `this`? For more information on importing JavaScript functions, see:\n\
                            https://wasm-bindgen.github.io/wasm-bindgen/examples/import-js.html"
                        );
                    }
                    FunctionPosition::Impl { .. } => {}
                }

                // We need to know *how* `self` is passed to the method (by
                // value or by reference) to generate the correct JS shim.
                assert!(method_self.is_none());
                method_self = Some(get_self_method(r));
            }
        }
    }

    // process function return data
    let ret_ty_override = opts.unchecked_return_type();
    let ret_desc = opts.return_description();
    let ret = match output {
        syn::ReturnType::Default => None,
        syn::ReturnType::Type(_, ty) => Some(ast::FunctionReturnData {
            r#type: replace_self(*ty),
            js_type: ret_ty_override
                .as_ref()
                .map_or::<Result<_, Diagnostic>, _>(Ok(None), |(ty, span)| {
                    check_invalid_type(ty, *span)?;
                    Ok(Some(ty.to_string()))
                })?,
            desc: ret_desc.as_ref().map_or::<Result<_, Diagnostic>, _>(
                Ok(None),
                |(desc, span)| {
                    check_js_comment_close(desc, *span)?;
                    Ok(Some(desc.to_string()))
                },
            )?,
        }),
    };
    // error if there were description or type override specified for
    // function return while it doesn't actually return anything
    if ret.is_none() && (ret_ty_override.is_some() || ret_desc.is_some()) {
        if let Some((_, span)) = ret_ty_override {
            return Err(Diagnostic::span_error(
                span,
                "cannot specify return type for a function that doesn't return",
            ));
        }
        if let Some((_, span)) = ret_desc {
            return Err(Diagnostic::span_error(
                span,
                "cannot specify return description for a function that doesn't return",
            ));
        }
    }

    let (name, name_span) = if let Some((js_name, js_name_span)) = opts.js_name() {
        // Reject `js_name = "[Symbol.<x>]"` for free Rust functions. Other
        // positions (methods, getters/setters, statics, types, etc.) handle
        // their own validation closer to where they have full context (e.g.
        // a parent extern-block `js_namespace`).
        if is_computed_key(js_name) && matches!(position, FunctionPosition::Free) {
            return Err(Diagnostic::span_error(
                js_name_span,
                "free functions with #[wasm_bindgen] do not support symbols in js_name",
            ));
        }
        // Callers that use the kind call `operation_kind`, which warns about
        // ignored options.
        let (kind, _) = pick_operation_kind(opts);
        let prefix = match kind {
            OperationKind::Setter(_) => "set_",
            _ => "",
        };
        (format!("{prefix}{js_name}"), js_name_span)
    } else {
        (decl_name.unraw().to_string(), decl_name.span())
    };

    Ok((
        ast::Function {
            name_span,
            paren_span,
            name,
            rust_attrs: attrs,
            rust_vis: vis,
            r#unsafe: matches!(sig.safety, syn::Safety::Unsafe(_)),
            r#async: sig.asyncness.is_some(),
            jspi: opts.jspi().is_some(),
            tokio: match opts.experimental_tokio() {
                Some(mode) => {
                    let span = opts
                        .attrs
                        .iter()
                        .find_map(|(_, attr)| match attr {
                            BindgenAttr::ExperimentalTokio(span, _) => Some(*span),
                            _ => None,
                        })
                        .unwrap();
                    if sig.asyncness.is_none() {
                        return Err(Diagnostic::span_error(
                            span,
                            "#[wasm_bindgen(experimental_tokio)] can only be applied to `async` functions",
                        ));
                    }
                    match mode.as_deref() {
                        None => Some(ast::TokioMode::Ambient),
                        Some("isolated") => Some(ast::TokioMode::Isolated),
                        Some(other) => {
                            return Err(Diagnostic::span_error(
                                span,
                                format!(
                                    "unknown tokio mode `{other}`; expected `experimental_tokio` or `experimental_tokio = \"isolated\"`"
                                ),
                            ))
                        }
                    }
                }
                None => None,
            },
            generate_typescript: opts.skip_typescript().is_none(),
            generate_jsdoc: opts.skip_jsdoc().is_none(),
            variadic: opts.variadic().is_some(),
            ret,
            arguments: arguments
                .into_iter()
                .zip(
                    args_attrs
                        .into_iter()
                        .flatten()
                        .chain(iter::repeat(FnArgAttrs::default())),
                )
                .map(|(pat_type, attrs)| ast::FunctionArgumentData {
                    pat_type,
                    js_name: attrs.js_name,
                    js_type: attrs.js_type,
                    optional: attrs.optional,
                    desc: attrs.desc,
                    seq_modes: attrs.seq_modes,
                })
                .collect(),
        },
        method_self,
    ))
}

/// Helper struct to store extracted function argument attrs
#[derive(Default, Clone)]
struct FnArgAttrs {
    js_name: Option<String>,
    js_type: Option<String>,
    optional: bool,
    desc: Option<String>,
    /// See [`ast::FunctionArgumentData::seq_modes`].
    seq_modes: Vec<ast::SeqMode>,
}

/// The `slice = ..` and `vec = ..` values given at one level, indexed by
/// [`ast::SeqKey`].
type SeqValues = [Option<ast::SeqValue>; 2];

const SEQ_KEYS: [ast::SeqKey; 2] = [ast::SeqKey::Slice, ast::SeqKey::Vec];

/// The `slice` and `vec` keys written on an exported function or argument,
/// each an error at its key. They only select what an imported function's
/// arguments become in JS.
fn export_seq_mode_errors(attrs: &BindgenAttrs) -> Vec<Diagnostic> {
    attrs
        .attrs
        .iter()
        .filter_map(|(used, attr)| {
            let (span, key) = match attr {
                BindgenAttr::Slice(span, _) => (span, "slice"),
                BindgenAttr::Vec(span, _) => (span, "vec"),
                _ => return None,
            };
            used.set(true);
            Some(Diagnostic::span_error(
                *span,
                format!("`{key}` only applies to arguments of imported JS functions"),
            ))
        })
        .collect()
}

/// The `slice = ..` and `vec = ..` values in a `#[wasm_bindgen(..)]`
/// attribute set. The deprecated `slice_to_array` is `slice = array`, so it
/// and `slice = ..` at one level could only agree or contradict, and are an
/// error naming both spans.
fn seq_values(attrs: &BindgenAttrs) -> Result<SeqValues, Diagnostic> {
    let mut values = [None; 2];
    for key in SEQ_KEYS {
        let ident = match key {
            ast::SeqKey::Slice => attrs.slice(),
            ast::SeqKey::Vec => attrs.vec(),
        };
        let Some(ident) = ident else { continue };
        values[key as usize] = Some(match (key, ident.to_string().as_str()) {
            (ast::SeqKey::Slice, "view") => ast::SeqValue::View,
            (_, "copy") => ast::SeqValue::Copy,
            (_, "array") => ast::SeqValue::Array,
            (ast::SeqKey::Slice, "transfer") => {
                bail_span!(
                    ident,
                    "`slice = transfer` is reserved and not yet supported"
                )
            }
            (ast::SeqKey::Vec, "view") => bail_span!(
                ident,
                "`vec = view` is not supported: owned data is freed after the call, so JS \
                 always receives a copy; use `vec = copy` or `vec = array`"
            ),
            (ast::SeqKey::Slice, other) => bail_span!(
                ident,
                "unknown slice mode `{other}`; expected `slice = view`, `slice = array` or \
                 `slice = copy`"
            ),
            (ast::SeqKey::Vec, other) => bail_span!(
                ident,
                "unknown vec mode `{other}`; expected `vec = copy` or `vec = array`"
            ),
        });
    }
    if let Some(alias_span) = attrs.slice_to_array() {
        if let Some(slice) = attrs.slice() {
            let msg = "cannot specify both `slice_to_array` and `slice`; use `slice = array`";
            Diagnostic::from_vec(vec![
                Diagnostic::span_error(*alias_span, msg),
                Diagnostic::span_error(slice.span(), msg),
            ])?;
        }
        values[ast::SeqKey::Slice as usize] = Some(ast::SeqValue::SliceToArray);
    }
    Ok(values)
}

/// A `&mut [T]` only works as a view: any other `slice` mode hands JS a copy,
/// so its writes would be silently discarded rather than written back. Checked
/// wherever the `&mut` is visible, inherited modes included, as for the
/// released `slice_to_array`; the CLI checks a mode written on an aliased one.
fn check_mut_slice(ty: &syn::Type, mode: ast::SeqMode) -> Result<(), Diagnostic> {
    let is_mut = crate::codegen::detect_slice_or_option_slice(ty).is_some_and(|s| s.is_mut);
    let (attr, shape) = match mode.value {
        _ if !is_mut || mode.key != ast::SeqKey::Slice => return Ok(()),
        ast::SeqValue::View => return Ok(()),
        ast::SeqValue::Array => ("slice = array", "plain `Array`"),
        ast::SeqValue::SliceToArray => ("slice_to_array", "plain `Array`"),
        ast::SeqValue::Copy => ("slice = copy", "typed array"),
    };
    Err(Diagnostic::spanned_error(
        ty,
        format!(
            "`{attr}` cannot be applied to a `&mut` slice: JS receives an owned \
             {shape}, so its writes are never written back into the caller's slice — use a \
             shared slice if JS only needs to read the elements, or set `slice = view` on \
             this argument (the mode may be inherited from the function or the enclosing \
             `extern \"C\"` block) to keep the writable typed-array view"
        ),
    ))
}

/// Extracts function arguments attributes.
///
/// `import` holds the inherited `slice` / `vec` values when `sig` belongs to
/// an imported (`extern "C"`) function. It is `None` for exported free
/// functions and impl-block methods, where the modes are a documented no-op.
fn extract_args_attrs(
    sig: &mut syn::Signature,
    import: Option<SeqValues>,
) -> Result<Vec<FnArgAttrs>, Diagnostic> {
    let mut args_attrs = vec![];
    let mut seen_optional: Option<Span> = None;
    // Collected rather than returned eagerly so that every offending
    // mode in the signature is reported in one compile.
    let mut seq_mode_errors = vec![];
    for input in sig.inputs.iter_mut() {
        if let syn::FnArg::Typed(pat_type) = input {
            let attrs = BindgenAttrs::find(&mut pat_type.attrs)?;

            // Check for mutually exclusive param type attributes
            let param_type = attrs.unchecked_param_type();
            let optional_param_type = attrs.unchecked_optional_param_type();

            if param_type.is_some() && optional_param_type.is_some() {
                // Find the positions and spans of both attributes in the attrs list
                let mut param_pos_and_span: Option<(usize, Span)> = None;
                let mut optional_pos_and_span: Option<(usize, Span)> = None;
                for (pos, (_, attr)) in attrs.attrs.iter().enumerate() {
                    match attr {
                        BindgenAttr::ParamType(span, _, _) => {
                            param_pos_and_span = Some((pos, *span));
                        }
                        BindgenAttr::OptionalParamType(span, _, _) => {
                            optional_pos_and_span = Some((pos, *span));
                        }
                        _ => {}
                    }
                }
                // Report error at the position of the attribute that appears later
                let error_span = match (param_pos_and_span, optional_pos_and_span) {
                    (Some((p_pos, p_span)), Some((o_pos, o_span))) => {
                        if p_pos > o_pos {
                            p_span
                        } else {
                            o_span
                        }
                    }
                    (Some((_, p_span)), None) => p_span,
                    (None, Some((_, o_span))) => o_span,
                    (None, None) => unreachable!(
                        "both param_type and optional_param_type are Some, but attrs not found"
                    ),
                };
                return Err(Diagnostic::span_error(
                    error_span,
                    "cannot use both `unchecked_param_type` and `unchecked_optional_param_type` on the same parameter",
                ));
            }

            // Determine the type and whether it's optional
            let js_type = param_type
                .or(optional_param_type)
                .map_or::<Result<_, Diagnostic>, _>(Ok(None), |(ty, span)| {
                    check_invalid_type(ty, span)?;
                    Ok(Some(ty.to_string()))
                })?;

            let is_optional = optional_param_type.is_some();

            // Check that a non-optional param doesn't follow an optional one
            if let Some(optional_span) = seen_optional {
                if !is_optional {
                    return Err(Diagnostic::span_error(
                        optional_span,
                        "a required parameter cannot follow an optional parameter",
                    ));
                }
            }
            if is_optional {
                if let Some((_, span)) = optional_param_type {
                    seen_optional = Some(span);
                }
            }

            let seq_modes = match &import {
                Some(inherited) => {
                    let own = seq_values(&attrs).unwrap_or_else(|diagnostic| {
                        seq_mode_errors.push(diagnostic);
                        [None; 2]
                    });
                    SEQ_KEYS
                        .into_iter()
                        .filter_map(|key| {
                            let own = own[key as usize];
                            let value = own.or(inherited[key as usize])?;
                            let mode = ast::SeqMode {
                                key,
                                value,
                                // `slice_to_array` keeps its released no-op on an
                                // argument it doesn't apply to.
                                explicit: own.is_some() && value != ast::SeqValue::SliceToArray,
                            };
                            let default = match key {
                                ast::SeqKey::Slice => ast::SeqValue::View,
                                ast::SeqKey::Vec => ast::SeqValue::Copy,
                            };
                            if !mode.explicit && value == default {
                                return None;
                            }
                            check_mut_slice(&pat_type.ty, mode)
                                .map_err(|diagnostic| seq_mode_errors.push(diagnostic))
                                .ok()?;
                            Some(mode)
                        })
                        .collect()
                }
                None => {
                    // `slice_to_array` keeps its released no-op on exports.
                    attrs.slice_to_array();
                    seq_mode_errors.extend(export_seq_mode_errors(&attrs));
                    vec![]
                }
            };

            let arg_attrs = FnArgAttrs {
                js_name: attrs
                    .js_name()
                    .map_or(Ok(None), |(js_name_override, span)| {
                        if is_computed_key(js_name_override) {
                            return Err(Diagnostic::span_error(
                                span,
                                "function arguments do not support symbols in js_name",
                            ));
                        }
                        if is_js_keyword(js_name_override) || !is_valid_ident(js_name_override) {
                            return Err(Diagnostic::span_error(span, "invalid JS identifier"));
                        }
                        Ok(Some(js_name_override.to_string()))
                    })?,
                js_type,
                optional: is_optional,
                desc: attrs
                    .param_description()
                    .map_or::<Result<_, Diagnostic>, _>(Ok(None), |(description, span)| {
                        check_js_comment_close(description, span)?;
                        Ok(Some(description.to_string()))
                    })?,
                seq_modes,
            };
            // throw error for any unused attrs
            attrs.enforce_used()?;
            args_attrs.push(arg_attrs);
        }
    }
    Diagnostic::from_vec(seq_mode_errors)?;
    Ok(args_attrs)
}

pub(crate) trait MacroParse<Ctx> {
    /// Parse the contents of an object into our AST, with a context if necessary.
    ///
    /// The context is used to have access to the attributes on `#[wasm_bindgen]`, and to allow
    /// writing to the output `TokenStream`.
    fn macro_parse(self, program: &mut ast::Program, context: Ctx) -> Result<(), Diagnostic>;
}

impl<'a> MacroParse<(Option<BindgenAttrs>, &'a mut TokenStream)> for syn::Item {
    fn macro_parse(
        self,
        program: &mut ast::Program,
        (opts, tokens): (Option<BindgenAttrs>, &'a mut TokenStream),
    ) -> Result<(), Diagnostic> {
        match self {
            syn::Item::Fn(mut f) => {
                let opts = opts.unwrap_or_default();
                if let Some(path) = opts.wasm_bindgen() {
                    program.wasm_bindgen = path.clone();
                }
                if let Some(path) = opts.js_sys() {
                    program.js_sys = path.clone();
                }
                if let Some(path) = opts.wasm_bindgen_futures() {
                    program.wasm_bindgen_futures = path.clone();
                }

                if opts.main().is_some() {
                    opts.check_used();
                    return main(program, f, tokens);
                }

                let no_mangle = f
                    .attrs
                    .iter()
                    .enumerate()
                    .find(|(_, m)| m.path().is_ident("no_mangle"));
                if let Some((i, _)) = no_mangle {
                    f.attrs.remove(i);
                }
                Diagnostic::from_vec(export_seq_mode_errors(&opts))?;
                // extract fn args attributes before parsing to tokens stream
                let args_attrs = extract_args_attrs(&mut f.sig, None)?;
                let comments = extract_doc_comments(&f.attrs);
                // If the function isn't used for anything other than being exported to JS,
                // it'll be unused when not building for the Wasm target and produce a
                // `dead_code` warning. So, add `#[allow(dead_code)]` before it to avoid that.
                tokens.extend(quote::quote! { #[allow(dead_code)] });
                f.to_tokens(tokens);
                if opts.start().is_some() {
                    if !f.sig.generics.params.is_empty() {
                        bail_span!(&f.sig.generics, "the start function cannot have generics",);
                    }
                    if !f.sig.inputs.is_empty() {
                        bail_span!(&f.sig.inputs, "the start function cannot have arguments",);
                    }
                }
                let method_kind = ast::MethodKind::Operation(ast::Operation {
                    is_static: true,
                    kind: operation_kind(&opts),
                });
                let rust_name = f.sig.ident.clone();
                let start = if opts.start().is_some() {
                    if opts.private().is_some() {
                        ast::StartKind::Private
                    } else {
                        ast::StartKind::Public
                    }
                } else {
                    ast::StartKind::None
                };

                if opts.this().is_some() && f.sig.inputs.is_empty() {
                    bail_span!(
                        &f.sig.inputs,
                        "functions taking a 'this' argument must have at least one parameter"
                    );
                }

                let js_namespace = opts.js_namespace().map(|(ns, _)| ns.0);
                program.exports.push(ast::Export {
                    comments,
                    function: f.convert((opts, args_attrs))?,
                    js_class: None,
                    js_namespace,
                    method_kind,
                    method_self: None,
                    rust_class: None,
                    rust_name,
                    start,
                    wasm_bindgen: program.wasm_bindgen.clone(),
                    wasm_bindgen_futures: program.wasm_bindgen_futures.clone(),
                    js_sys: program.js_sys.clone(),
                });
            }
            syn::Item::Impl(mut i) => {
                let opts = opts.unwrap_or_default();
                // The methods take their crate paths from the class marker,
                // which reads them off `program`.
                if let Some(path) = opts.wasm_bindgen() {
                    program.wasm_bindgen = path.clone();
                }
                if let Some(path) = opts.js_sys() {
                    program.js_sys = path.clone();
                }
                if let Some(path) = opts.wasm_bindgen_futures() {
                    program.wasm_bindgen_futures = path.clone();
                }
                Diagnostic::from_vec(export_seq_mode_errors(&opts))?;
                (&mut i).macro_parse(program, opts)?;
                i.to_tokens(tokens);
            }
            syn::Item::ForeignMod(mut f) => {
                let opts = match opts {
                    Some(opts) => opts,
                    None => BindgenAttrs::find(&mut f.attrs)?,
                };
                f.macro_parse(program, opts)?;
            }
            syn::Item::Enum(mut e) => {
                let opts = match opts {
                    Some(opts) => opts,
                    None => BindgenAttrs::find(&mut e.attrs)?,
                };
                e.macro_parse(program, (tokens, opts))?;
            }
            syn::Item::Const(mut c) => {
                let opts = match opts {
                    Some(opts) => opts,
                    None => BindgenAttrs::find(&mut c.attrs)?,
                };
                c.macro_parse(program, opts)?;
            }
            _ => {
                bail_span!(
                    self,
                    "#[wasm_bindgen] can only be applied to a function, \
                     struct, enum, impl, or extern block",
                );
            }
        }

        Ok(())
    }
}

impl MacroParse<BindgenAttrs> for &mut syn::ItemImpl {
    fn macro_parse(self, program: &mut ast::Program, opts: BindgenAttrs) -> Result<(), Diagnostic> {
        if self.modifiers.defaultness.is_some() {
            bail_span!(
                self.modifiers.defaultness,
                "#[wasm_bindgen] default impls are not supported"
            );
        }
        if self.unsafety.is_some() {
            bail_span!(
                self.unsafety,
                "#[wasm_bindgen] unsafe impls are not supported"
            );
        }
        if let Some((path, _)) = &self.trait_ {
            bail_span!(path, "#[wasm_bindgen] trait impls are not supported");
        }
        if !self.generics.params.is_empty() {
            bail_span!(
                self.generics,
                "#[wasm_bindgen] generic impls aren't supported"
            );
        }
        let name = match get_ty(&self.self_ty) {
            syn::Type::Path(syn::TypePath {
                attrs: _,
                qself: None,
                ref path,
            }) => path,
            _ => bail_span!(
                self.self_ty,
                "unsupported self type in #[wasm_bindgen] impl"
            ),
        };
        let mut errors = Vec::new();
        for item in self.items.iter_mut() {
            if let Err(e) = prepare_for_impl_recursion(item, name, program, &opts) {
                errors.push(e);
            }
        }
        Diagnostic::from_vec(errors)?;
        opts.check_used();
        Ok(())
    }
}

// Prepare for recursion into an `impl` block. Here we want to attach an
// internal attribute, `__wasm_bindgen_class_marker`, with any metadata we need
// to pass from the impl to the impl item. Recursive macro expansion will then
// expand the `__wasm_bindgen_class_marker` attribute.
//
// Note that we currently do this because inner items may have things like cfgs
// on them, so we want to expand the impl first, let the insides get cfg'd, and
// then go for the rest.
fn prepare_for_impl_recursion(
    item: &mut syn::ImplItem,
    class: &syn::Path,
    program: &ast::Program,
    impl_opts: &BindgenAttrs,
) -> Result<(), Diagnostic> {
    let method = match item {
        syn::ImplItem::Fn(m) => m,
        syn::ImplItem::Const(_) => {
            bail_span!(
                &*item,
                "const definitions aren't supported with #[wasm_bindgen]"
            );
        }
        syn::ImplItem::Type(_) => bail_span!(
            &*item,
            "type definitions in impls aren't supported with #[wasm_bindgen]"
        ),
        syn::ImplItem::Macro(_) => {
            // In theory we want to allow this, but we have no way of expanding
            // the macro and then placing our magical attributes on the expanded
            // functions. As a result, just disallow it for now to hopefully
            // ward off buggy results from this macro.
            bail_span!(&*item, "macros in impls aren't supported");
        }
        syn::ImplItem::Verbatim(_) => panic!("unparsed impl item?"),
        other => bail_span!(other, "failed to parse this item as a known item"),
    };

    let ident = extract_path_ident(class, false)?;

    // Default `js_class` to the impl's `Self` Rust ident when not given.
    // This is a backwards-compatible quirk: `js_class` is semantically the
    // JS-side name of the class being implemented (mirror of the struct's
    // `js_name`), but the macro can't see the struct's attrs cross-
    // invocation, so it falls back to the Rust ident. The current scheme
    // works because:
    //
    //   * `exported_classes` is keyed by rust_name (always unique because
    //     wasm-ld enforces shim-symbol uniqueness, which is derived from
    //     `js_class` lowercased + fn name).
    //   * When the struct sets `js_name = "Foo"`, the struct registration
    //     populates `class.identifier` from `qualified_name`, so the JS
    //     output uses the user-intended name even though the
    //     `exported_classes` key is the Rust ident.
    //
    // In a future major version `js_class` should become MANDATORY when
    // the struct declares `js_name` (and the matching `extends_js_class` /
    // `extends_js_namespace` attributes should be introduced for the
    // inheritance counterpart). Until then the default-to-Self-ident path
    // is preserved for source-compatibility, and the JS-identity-vs-Rust-
    // identity split is patched over via wasm-ld's symbol uniqueness
    // enforcement plus the rust_name keyed `exported_classes` map.
    let js_class = impl_opts
        .js_class()
        .map(|s| s.0.to_string())
        .unwrap_or(ident.unraw().to_string());

    // The impl's `js_namespace` is forwarded to the per-method `ClassMarker`
    // so the eventual `ast::Export` for each method carries the namespace.
    // This is what makes the emitted wasm shim symbol (and the
    // `exported_classes` lookup key in cli-support) namespace-unique — without
    // it, two classes sharing a `js_class` in different namespaces would emit
    // colliding shim symbols and route their methods to the same entry.
    let js_namespace_segments: Vec<String> = impl_opts
        .js_namespace()
        .map(|(ns, _)| ns.0)
        .unwrap_or_default();
    let js_namespace_lits = js_namespace_segments
        .iter()
        .map(|s| syn::LitStr::new(s, proc_macro2::Span::call_site()))
        .collect::<Vec<_>>();
    let js_namespace_tokens = if js_namespace_lits.is_empty() {
        quote::quote! {}
    } else {
        quote::quote! { , js_namespace = [ #(#js_namespace_lits),* ] }
    };

    let wasm_bindgen = &program.wasm_bindgen;
    let wasm_bindgen_futures = &program.wasm_bindgen_futures;
    let js_sys = &program.js_sys;
    method.attrs.insert(
        0,
        syn::Attribute {
            pound_token: Default::default(),
            style: syn::AttrStyle::Outer,
            bracket_token: Default::default(),
            meta: syn::parse_quote! { #wasm_bindgen::prelude::__wasm_bindgen_class_marker(#class = #js_class #js_namespace_tokens, wasm_bindgen = #wasm_bindgen, wasm_bindgen_futures = #wasm_bindgen_futures, js_sys = #js_sys) },
        },
    );

    Ok(())
}

impl MacroParse<&ClassMarker> for &mut syn::ImplItemFn {
    fn macro_parse(
        self,
        program: &mut ast::Program,
        ClassMarker {
            class,
            js_class,
            js_namespace,
            wasm_bindgen,
            wasm_bindgen_futures,
            js_sys,
        }: &ClassMarker,
    ) -> Result<(), Diagnostic> {
        program.wasm_bindgen = wasm_bindgen.clone();
        program.wasm_bindgen_futures = wasm_bindgen_futures.clone();
        program.js_sys = js_sys.clone();

        match self.vis {
            syn::Visibility::Public(_) => {}
            _ => return Ok(()),
        }
        if self.modifiers.defaultness.is_some() {
            panic!("default methods are not supported");
        }
        if self.sig.constness.is_some() {
            bail_span!(
                self.sig.constness,
                "can only #[wasm_bindgen] non-const functions",
            );
        }

        let opts = BindgenAttrs::find(&mut self.attrs)?;
        Diagnostic::from_vec(export_seq_mode_errors(&opts))?;

        if opts.this().is_some() {
            bail_span!(
                &self.sig.ident,
                "#[wasm_bindgen(this)] cannot be used on impl block methods; \
                 it is only valid on free functions"
            );
        }

        let comments = extract_doc_comments(&self.attrs);
        let args_attrs: Vec<FnArgAttrs> = extract_args_attrs(&mut self.sig, None)?;
        let (function, method_self) = function_from_decl(
            &self.sig.ident,
            &opts,
            self.sig.clone(),
            self.attrs.clone(),
            self.vis.clone(),
            FunctionPosition::Impl { self_ty: class },
            Some(args_attrs),
        )?;
        let method_kind = if opts.constructor().is_some() {
            ast::MethodKind::Constructor
        } else {
            let is_static = method_self.is_none();
            let kind = operation_kind(&opts);
            ast::MethodKind::Operation(ast::Operation { is_static, kind })
        };

        if function.jspi {
            match &method_kind {
                ast::MethodKind::Constructor => {
                    if let Some(span) = opts.jspi() {
                        return Err(Diagnostic::span_error(
                            *span,
                            "`jspi` cannot be used on constructors",
                        ));
                    }
                }
                ast::MethodKind::Operation(ast::Operation { kind, .. }) => match kind {
                    ast::OperationKind::Getter(_)
                    | ast::OperationKind::Setter(_)
                    | ast::OperationKind::IndexingGetter
                    | ast::OperationKind::IndexingSetter
                    | ast::OperationKind::IndexingDeleter => {
                        if let Some(span) = opts.jspi() {
                            return Err(Diagnostic::span_error(
                                *span,
                                "`jspi` cannot be used on getters or setters",
                            ));
                        }
                    }
                    _ => {}
                },
            }
        }

        // Validate that js_namespace is not used on methods
        if let Some((_, span)) = opts.js_namespace() {
            return Err(Diagnostic::span_error(
                span[0],
                "`js_namespace` cannot be used on methods, getters, setters, or static methods. \
                Use `js_namespace` on the exported struct definition instead to put the entire class in a namespace.",
            ));
        }

        program.exports.push(ast::Export {
            comments,
            function,
            js_class: Some(js_class.to_string()),
            // Propagate the impl-block `js_namespace` so the wasm shim
            // symbol and the `exported_classes` key are namespace-aware.
            // Two classes that share a `js_class` in different namespaces
            // (e.g. `P.Foo` and `Q.Foo`) would otherwise emit colliding
            // shim symbols and route their methods to the same entry.
            js_namespace: js_namespace.clone(),
            method_kind,
            method_self,
            rust_class: Some(class.clone()),
            rust_name: self.sig.ident.clone(),
            start: ast::StartKind::None,
            wasm_bindgen: program.wasm_bindgen.clone(),
            wasm_bindgen_futures: program.wasm_bindgen_futures.clone(),
            js_sys: program.js_sys.clone(),
        });
        opts.check_used();
        Ok(())
    }
}

/// The `is_type_of` of each variant of an enum, which is the one attribute
/// that is read of a variant. Every other is left as it is written: unread,
/// and with it dropped where the variants are not emitted as they are
/// written, and for rustc to reject where they are.
fn variant_is_type_of(
    enum_: &syn::ItemEnum,
) -> Result<Vec<Option<(Span, ast::IsTypeOf)>>, Diagnostic> {
    let mut tests = Vec::new();
    for variant in enum_.variants.iter() {
        let mut test = None;
        for attr in variant.attrs.iter() {
            if attr.path().segments[0].ident != "wasm_bindgen" {
                continue;
            }
            let syn::Meta::List(list) = &attr.meta else {
                continue;
            };
            if !matches!(list.delimiter, MacroDelimiter::Paren(_)) {
                continue;
            }
            for (span, is_type_of) in list.parse_args_with(parse_variant_is_type_of)? {
                if test.is_some() {
                    return Err(Diagnostic::span_error(
                        span,
                        "unused wasm_bindgen attribute",
                    ));
                }
                test = Some((span, is_type_of));
            }
        }
        tests.push(test);
    }
    Ok(tests)
}

/// Parses each `is_type_of` among the attributes of a variant, and skips the
/// others, which are separated by the commas outside of any brackets.
fn parse_variant_is_type_of(input: ParseStream) -> SynResult<Vec<(Span, ast::IsTypeOf)>> {
    let mut found = Vec::new();
    while !input.is_empty() {
        if matches!(input.fork().parse(), Ok(AnyIdent(name)) if name.unraw() == "is_type_of") {
            if let BindgenAttr::IsTypeOf(span, is_type_of) = input.parse()? {
                found.push((span, is_type_of));
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        } else {
            while !input.is_empty() && input.parse::<Token![,]>().is_err() {
                input.parse::<proc_macro2::TokenTree>()?;
            }
        }
    }
    Ok(found)
}

/// As [`variant_is_type_of`], for an enum whose variants have no payload for
/// a test to tell.
fn no_variant_is_type_of(enum_: &syn::ItemEnum) -> Result<(), Diagnostic> {
    match variant_is_type_of(enum_)?.into_iter().flatten().next() {
        Some((span, _)) => Err(Diagnostic::span_error(span, VARIANT_IS_TYPE_OF)),
        None => Ok(()),
    }
}

const VARIANT_IS_TYPE_OF: &str =
    "the `is_type_of` attribute is only supported on the tuple variants of dynamic unions";

fn string_enum(
    enum_: syn::ItemEnum,
    program: &mut ast::Program,
    js_name: String,
    generate_typescript: bool,
    private: bool,
    comments: Vec<String>,
    js_namespace: Option<Vec<String>>,
) -> Result<(), Diagnostic> {
    let mut variants = vec![];
    let mut literals = EnumLiterals::default();

    no_variant_is_type_of(&enum_)?;

    for v in enum_.variants.iter() {
        let (_, expr) = match &v.discriminant {
            Some(pair) => pair,
            None => {
                bail_span!(
                    v,
                    "all variants of a string enum must have a string, boolean or number \
                     literal value"
                );
            }
        };
        literals.push(v, expr)?;
        variants.push(v.ident.clone());
    }
    let variant_values = literals.finish()?;

    program.imports.push(ast::Import {
        module: None,
        js_namespace: None,
        reexport: None,
        kind: ast::ImportKind::Enum(ast::StringEnum {
            vis: enum_.vis,
            name: enum_.ident,
            export_name: js_name,
            variants,
            variant_values,
            comments,
            rust_attrs: enum_.attrs,
            generate_typescript,
            private,
            js_namespace,
            wasm_bindgen: program.wasm_bindgen.clone(),
        }),
    });

    Ok(())
}

/// Where a `cfg_attr` holds a `wasm_bindgen` attribute, which is applied or
/// not where this macro doesn't see.
fn cfg_attr_wasm_bindgen(meta: &syn::Meta) -> Option<Span> {
    use syn::parse::Parser;

    let syn::Meta::List(list) = meta else {
        return None;
    };
    if !list.path.is_ident("cfg_attr") {
        return None;
    }
    let metas = syn::punctuated::Punctuated::<syn::Meta, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .ok()?;
    metas.iter().skip(1).find_map(|meta| {
        if meta.path().segments[0].ident == "wasm_bindgen" {
            Some(meta.path().span())
        } else {
            cfg_attr_wasm_bindgen(meta)
        }
    })
}

/// The `is_type_of` of each variant of a dynamic union, which a variant has
/// where its payload is read by a test.
fn variant_is_type_of_tests(
    enum_: &syn::ItemEnum,
    fallback: bool,
) -> Result<Vec<Option<ast::IsTypeOf>>, Diagnostic> {
    let tests = variant_is_type_of(enum_)?;
    let is_tuple = |v: &syn::Variant| matches!(v.fields, syn::Fields::Unnamed(_));
    let last_tuple = enum_.variants.iter().rposition(is_tuple);
    let mut is_type_of = Vec::new();
    for (i, (v, test)) in enum_.variants.iter().zip(tests).enumerate() {
        if let Some(span) = v.attrs.iter().find_map(|a| cfg_attr_wasm_bindgen(&a.meta)) {
            return Err(Diagnostic::span_error(
                span,
                "a `wasm_bindgen` attribute in a `cfg_attr` is not supported on a variant \
                 of a dynamic union, where it would not be read",
            ));
        }
        let Some((span, test)) = test else {
            is_type_of.push(None);
            continue;
        };
        if !is_tuple(v) {
            return Err(Diagnostic::span_error(span, VARIANT_IS_TYPE_OF));
        }
        if fallback && Some(i) == last_tuple {
            return Err(Diagnostic::span_error(
                span,
                "the `is_type_of` of the last tuple variant of a `fallback` union would never \
                 run: the variant takes every value that no variant before it does",
            ));
        }
        is_type_of.push(Some(test));
    }
    Ok(is_type_of)
}

fn dynamic_union(
    enum_: syn::ItemEnum,
    program: &mut ast::Program,
    js_name: String,
    generate_typescript: bool,
    private: bool,
    fallback: bool,
    comments: Vec<String>,
) -> Result<(), Diagnostic> {
    let mut variants = vec![];
    let mut literals = EnumLiterals::default();
    let mut variant_fields = vec![];
    let mut variant_is_type_of = vec![];
    let mut variant_is_type_of_shims = vec![];

    let tests = variant_is_type_of_tests(&enum_, fallback)?;
    let enum_name = enum_.ident.unraw().to_string();

    for (v, test) in enum_.variants.iter().zip(tests) {
        // As the shim of the test of a type: `codegen::type_test_fn` tells
        // apart those of two enums of one name that name classes.
        variant_is_type_of_shims.push(match &test {
            Some(ast::IsTypeOf::Test(test)) => {
                let variant_name = v.ident.unraw().to_string();
                let hash = ShortHash((test, &enum_name, &variant_name));
                format!("__wbg_istypeof_{enum_name}_{variant_name}_{hash}")
            }
            Some(ast::IsTypeOf::Expr(_)) | None => String::new(),
        });
        variant_is_type_of.push(test);

        match &v.fields {
            syn::Fields::Unit => {
                let (_, expr) = match &v.discriminant {
                    Some(pair) => pair,
                    None => {
                        bail_span!(
                            v,
                            "all unit variants of a string enum must have a string, boolean \
                             or number literal value"
                        );
                    }
                };
                literals.push(v, expr)?;
                variants.push(v.ident.clone());
                variant_fields.push(Vec::new());
            }
            syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                variants.push(v.ident.clone());
                literals.push_placeholder();
                variant_fields.push(vec![fields.unnamed.first().unwrap().ty.clone()]);
            }
            _ => {
                bail_span!(
                    v.fields,
                    "string enum variants with fields must have exactly one unnamed field"
                );
            }
        }
    }
    let variant_values = literals.finish()?;

    program.imports.push(ast::Import {
        module: None,
        js_namespace: None,
        reexport: None,
        kind: ast::ImportKind::DynamicUnion(ast::DynamicUnion {
            vis: enum_.vis,
            name: enum_.ident,
            js_name,
            variants,
            variant_values,
            variant_fields,
            variant_is_type_of,
            variant_is_type_of_shims,
            comments,
            rust_attrs: enum_.attrs,
            generate_typescript,
            private,
            fallback,
            wasm_bindgen: program.wasm_bindgen.clone(),
        }),
    });

    Ok(())
}

/// The literals of an enum's unit variants, in the order of its variants.
#[derive(Default)]
struct EnumLiterals<'a> {
    values: Vec<ast::EnumLiteral>,
    variants: Vec<Option<&'a syn::Variant>>,
}

impl<'a> EnumLiterals<'a> {
    fn push(&mut self, variant: &'a syn::Variant, expr: &syn::Expr) -> Result<(), Diagnostic> {
        self.values.push(enum_literal(expr)?);
        self.variants.push(Some(variant));
        Ok(())
    }

    /// A tuple variant of a dynamic union, which has no literal.
    fn push_placeholder(&mut self) {
        self.values.push(ast::EnumLiteral::String(String::new()));
        self.variants.push(None);
    }

    /// Two variants of one literal are an error wherever a variant has a
    /// boolean or number literal. Enums of strings alone are left as they
    /// were before those were accepted.
    fn finish(self) -> Result<Vec<ast::EnumLiteral>, Diagnostic> {
        let literals = || {
            self.values
                .iter()
                .zip(&self.variants)
                .filter_map(|(value, variant)| Some((value, (*variant)?)))
        };
        if literals().any(|(value, _)| !matches!(value, ast::EnumLiteral::String(_))) {
            for (idx, (value, variant)) in literals().enumerate() {
                if let Some((_, first)) = literals().take(idx).find(|(other, _)| *other == value) {
                    let text = match value {
                        ast::EnumLiteral::String(s) => format!("{s:?}"),
                        ast::EnumLiteral::Boolean(b) => b.to_string(),
                        ast::EnumLiteral::Number(n) => n.clone(),
                    };
                    bail_span!(
                        variant,
                        "discriminant value `{}` is already used by {} in this enum",
                        text,
                        first.ident
                    );
                }
            }
        }
        Ok(self.values)
    }
}

/// The literal of a unit variant of a string enum or a dynamic union.
fn enum_literal(expr: &syn::Expr) -> Result<ast::EnumLiteral, Diagnostic> {
    let (negative, lit) = match get_expr(expr) {
        syn::Expr::Lit(syn::ExprLit { lit, .. }) => (false, lit),
        syn::Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr: inner,
            ..
        }) => match get_expr(inner) {
            syn::Expr::Lit(syn::ExprLit {
                lit: lit @ (syn::Lit::Int(_) | syn::Lit::Float(_)),
                ..
            }) => (true, lit),
            _ => bail_span!(expr, "{}", NOT_AN_ENUM_LITERAL),
        },
        _ => bail_span!(expr, "{}", NOT_AN_ENUM_LITERAL),
    };
    let number = match lit {
        syn::Lit::Str(s) => return Ok(ast::EnumLiteral::String(s.value())),
        syn::Lit::Bool(b) => return Ok(ast::EnumLiteral::Boolean(b.value)),
        syn::Lit::Int(int) => match int.base10_parse::<u64>() {
            // The integers a JS number holds exactly.
            Ok(value) if value < 1 << 53 => value as f64,
            _ => bail_span!(
                expr,
                "integer discriminant `{}` is outside of a JS number's safe integer range",
                expr.to_token_stream()
            ),
        },
        syn::Lit::Float(float) => match float.base10_parse::<f64>() {
            Ok(value) if value.is_finite() => value,
            _ => bail_span!(
                expr,
                "float discriminant `{}` is not a finite number",
                expr.to_token_stream()
            ),
        },
        _ => bail_span!(expr, "{}", NOT_AN_ENUM_LITERAL),
    };
    // Zero has no sign under JS's strict equality, which tells the variants.
    let number = if negative && number != 0.0 {
        -number
    } else {
        number
    };
    Ok(ast::EnumLiteral::Number(number.to_string()))
}

const NOT_AN_ENUM_LITERAL: &str =
    "string enums with #[wasm_bindgen] may only have string, boolean or number literal values";

/// Represents a possibly negative numeric value as base 10 digits.
struct NumericValue<'a> {
    negative: bool,
    base10_digits: &'a str,
}
impl<'a> NumericValue<'a> {
    fn from_expr(expr: &'a syn::Expr) -> Option<Self> {
        match get_expr(expr) {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(int_lit),
                ..
            }) => Some(Self {
                negative: false,
                base10_digits: int_lit.base10_digits(),
            }),
            syn::Expr::Unary(syn::ExprUnary {
                op: syn::UnOp::Neg(_),
                expr,
                ..
            }) => Self::from_expr(expr).map(|n| n.neg()),
            _ => None,
        }
    }

    fn parse(&self) -> Option<i64> {
        let mut value = self.base10_digits.parse::<i64>().ok()?;
        if self.negative {
            value = -value;
        }
        Some(value)
    }

    fn neg(self) -> Self {
        Self {
            negative: !self.negative,
            base10_digits: self.base10_digits,
        }
    }
}

impl<'a> MacroParse<(&'a mut TokenStream, BindgenAttrs)> for syn::ItemEnum {
    fn macro_parse(
        self,
        program: &mut ast::Program,
        (tokens, opts): (&'a mut TokenStream, BindgenAttrs),
    ) -> Result<(), Diagnostic> {
        if self.variants.is_empty() {
            bail_span!(self, "cannot export empty enums to JS");
        }

        let generate_typescript = opts.skip_typescript().is_none();
        let private = opts.private().is_some();
        let fallback = opts.fallback().is_some();
        let comments = extract_doc_comments(&self.attrs);
        let js_name = opts
            .js_name_no_symbol("enums with #[wasm_bindgen]")?
            .map_or_else(|| self.ident.unraw().to_string(), |s| s.to_string());
        if is_js_keyword(&js_name) && js_name != "default" {
            bail_span!(
                self.ident,
                "enum cannot use the JS keyword `{}` as its name",
                js_name
            );
        }

        let js_namespace = opts.js_namespace().map(|(ns, _)| ns.0);
        opts.check_used();

        // Check if the enum is a dynamic union, based on having singular unnamed variants
        let mut has_unnamed_fields = false;
        for variant in self.variants.iter() {
            match &variant.fields {
                syn::Fields::Unit => (), // Unit variants are always allowed
                syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                    has_unnamed_fields = true;
                }
                syn::Fields::Unnamed(_) => bail_span!(
                    variant.fields,
                    "enum variants with fields must have exactly one unnamed field"
                ),
                syn::Fields::Named(_) => {
                    bail_span!(variant.fields, "enum variants cannot have named fields")
                }
            }
        }
        if has_unnamed_fields {
            return dynamic_union(
                self,
                program,
                js_name,
                generate_typescript,
                private,
                fallback,
                comments,
            );
        }

        // The `fallback` attribute only applies to dynamic unions.
        if fallback {
            bail_span!(
                self,
                "the `fallback` attribute is only supported on dynamic unions \
                 (enums with at least one tuple variant)"
            );
        }

        // An enum is a string enum when a variant has a string or boolean
        // discriminant. One of numbers alone is a C-style enum.
        let is_string_enum = self.variants.iter().any(|v| {
            matches!(
                v.discriminant.as_ref().map(|(_, expr)| get_expr(expr)),
                Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(_) | syn::Lit::Bool(_),
                    ..
                }))
            )
        });
        if is_string_enum {
            return string_enum(
                self,
                program,
                js_name,
                generate_typescript,
                private,
                comments,
                js_namespace,
            );
        }

        match self.vis {
            syn::Visibility::Public(_) => {}
            _ => bail_span!(self, "only public enums are allowed with #[wasm_bindgen]"),
        }

        no_variant_is_type_of(&self)?;

        // Go through all variants once first to determine whether the enum is
        // signed or unsigned. We don't need to actually parse the discriminant
        // values yet, we just need to know their sign. The actual parsing is
        // done in a second pass.
        let signed = self.variants.iter().any(|v| match &v.discriminant {
            Some((_, expr)) => NumericValue::from_expr(expr).is_some_and(|n| n.negative),
            None => false,
        });
        let underlying_min = if signed { i32::MIN as i64 } else { 0 };
        let underlying_max = if signed {
            i32::MAX as i64
        } else {
            u32::MAX as i64
        };

        let mut last_discriminant: Option<i64> = None;
        let mut discriminant_map: HashMap<i64, &syn::Variant> = HashMap::new();

        let variants = self
            .variants
            .iter()
            .map(|v| {
                let value: i64 = match &v.discriminant {
                    Some((_, expr)) => match NumericValue::from_expr(expr).and_then(|n| n.parse()) {
                        Some(value) => value,
                        _ => bail_span!(
                            expr,
                            "C-style enums with #[wasm_bindgen] may only have \
                             numeric literal values that fit in a 32-bit integer as discriminants. \
                             Expressions or variables are not supported.",
                        ),
                    },
                    None => {
                        // Use the same algorithm as rustc to determine the next discriminant
                        // https://doc.rust-lang.org/reference/items/enumerations.html#implicit-discriminants
                        last_discriminant.map_or(0, |last| last + 1)
                    }
                };

                last_discriminant = Some(value);

                // check that the value fits within the underlying type
                let underlying = if signed { "i32" } else { "u32" };
                let numbers = if signed { "signed numbers" } else { "unsigned numbers" };
                if value < underlying_min {
                    bail_span!(
                        v,
                        "C-style enums with #[wasm_bindgen] can only support {0} that can be represented by `{2}`, \
                        but `{1}` is too small for `{2}`",
                        numbers,
                        value,
                        underlying
                    );
                }
                if value > underlying_max {
                    bail_span!(
                        v,
                        "C-style enums with #[wasm_bindgen] can only support {0} that can be represented by `{2}`, \
                        but `{1}` is too large for `{2}`",
                        numbers,
                        value,
                        underlying
                    );
                }

                // detect duplicate discriminants
                if let Some(old) = discriminant_map.insert(value, v) {
                    bail_span!(
                        v,
                        "discriminant value `{}` is already used by {} in this enum",
                        value,
                        old.ident
                    );
                }

                let comments = extract_doc_comments(&v.attrs);
                Ok(ast::Variant {
                    rust_name: v.ident.clone(),
                    js_name: v.ident.unraw().to_string(),
                    // due to the above checks, we know that the value fits
                    // within 32 bits, so this cast doesn't lose any information
                    value: value as u32,
                    comments,
                })
            })
            .collect::<Result<Vec<_>, Diagnostic>>()?;

        // To make all the code handling holes simpler, we only consider
        // non-negative holes. This allows us to use `u32` to represent holes.
        let hole = (0..=underlying_max)
            .find(|v| !discriminant_map.contains_key(v))
            .unwrap() as u32;

        self.to_tokens(tokens);

        program.enums.push(ast::Enum {
            rust_name: self.ident,
            js_name,
            signed,
            variants,
            comments,
            hole,
            generate_typescript,
            private,
            js_namespace,
            wasm_bindgen: program.wasm_bindgen.clone(),
        });
        Ok(())
    }
}

impl MacroParse<BindgenAttrs> for syn::ItemConst {
    fn macro_parse(self, program: &mut ast::Program, opts: BindgenAttrs) -> Result<(), Diagnostic> {
        // Shortcut
        if opts.typescript_custom_section().is_none() {
            bail_span!(self, "#[wasm_bindgen] will not work on constants unless you are defining a #[wasm_bindgen(typescript_custom_section)].");
        }

        let typescript_custom_section = match get_expr(&self.expr) {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(litstr),
                ..
            }) => ast::LitOrExpr::Lit(litstr.value()),
            expr => ast::LitOrExpr::Expr(expr.clone()),
        };

        program
            .typescript_custom_sections
            .push(typescript_custom_section);

        opts.check_used();

        Ok(())
    }
}

impl MacroParse<BindgenAttrs> for syn::ItemForeignMod {
    fn macro_parse(self, program: &mut ast::Program, opts: BindgenAttrs) -> Result<(), Diagnostic> {
        let mut errors = Vec::new();
        let import_start = program.imports.len();
        if let Some(other) = self.abi.name.filter(|l| l.value() != "C") {
            errors.push(err_span!(
                other,
                "only foreign mods with the `C` ABI are allowed"
            ));
        }
        let js_namespace = opts.js_namespace().map(|(s, _)| s);
        let module = module_from_opts(program, &opts)
            .map_err(|e| errors.push(e))
            .unwrap_or_default();
        let seq_values = seq_values(&opts).unwrap_or_else(|diagnostic| {
            errors.push(diagnostic);
            [None; 2]
        });
        let generic_per_mono = opts.experimental_generic_mono().is_some();
        let block_types = block_types(&self.items);
        for item in self.items.into_iter() {
            let ctx = ForeignItemCtx {
                module: module.clone(),
                js_namespace: js_namespace.clone(),
                seq_values,
                generic_per_mono,
                block_types: &block_types,
            };
            if let Err(e) = item.macro_parse(program, ctx) {
                errors.push(e);
            }
        }
        add_class_cfg_to_function_shims(&mut program.imports[import_start..]);
        Diagnostic::from_vec(errors)?;
        opts.check_used();
        Ok(())
    }
}

fn add_class_cfg_to_function_shims(imports: &mut [ast::Import]) {
    let mut type_cfgs = HashMap::<String, Vec<Vec<String>>>::new();
    for import in imports.iter() {
        let ast::ImportKind::Type(type_) = &import.kind else {
            continue;
        };
        let mut cfg = crate::cfg_gate_attrs(&type_.attrs)
            .iter()
            .map(ToTokens::to_token_stream)
            .map(|tokens| tokens.to_string())
            .collect::<Vec<_>>();
        cfg.sort();
        type_cfgs
            .entry(type_.rust_name.unraw().to_string())
            .or_default()
            .push(cfg);
    }

    for import in imports {
        let ast::ImportKind::Function(function) = &mut import.kind else {
            continue;
        };
        let ast::ImportFunctionKind::Method { ty, kind, .. } = &function.kind else {
            continue;
        };
        let syn::Type::Path(syn::TypePath {
            attrs: _,
            qself: None,
            path,
        }) = get_ty(ty)
        else {
            continue;
        };
        let is_constructor = matches!(kind, ast::MethodKind::Constructor);
        let is_local_path = path.leading_colon.is_none()
            && (path.segments.len() == 1
                || path
                    .segments
                    .first()
                    .is_some_and(|segment| segment.ident == "self" || segment.ident == "crate"));
        if !is_constructor && !is_local_path {
            continue;
        }
        let Some(name) = path
            .segments
            .last()
            .map(|segment| segment.ident.unraw().to_string())
        else {
            continue;
        };
        let Some(candidates) = type_cfgs.get_mut(&name) else {
            continue;
        };
        if candidates.iter().any(Vec::is_empty) {
            continue;
        }
        candidates.sort();
        let old_shim = function.shim.to_string();
        let hash = ShortHash((&old_shim, &*candidates));
        function.shim = Ident::new(&format!("{old_shim}_{hash}"), function.shim.span());
    }
}

/// The JS class of each type imported by an `extern "C"` block, keyed by its
/// Rust identifier: its `js_name` and its own `js_namespace`, if any. A type
/// declared more than once (e.g. under different `#[cfg]`s) with differing JS
/// classes maps to `None`, since it is then ambiguous which one is meant.
type BlockTypes = HashMap<String, Option<(String, Option<Vec<String>>)>>;

/// Collects the [`BlockTypes`] of an `extern "C"` block's items.
fn block_types(items: &[syn::ForeignItem]) -> BlockTypes {
    let mut types = BlockTypes::new();
    for item in items {
        let syn::ForeignItem::Type(t) = item else {
            continue;
        };
        // Only peek at the attributes here: the type's own conversion parses
        // them again, and reports any errors and unused attributes.
        let Ok(opts) = BindgenAttrs::find(&mut t.attrs.clone()) else {
            continue;
        };
        let class = match opts.js_name() {
            Some((js_name, _)) if is_computed_key(js_name) => None,
            Some((js_name, _)) => Some(js_name.to_string()),
            None => Some(t.ident.unraw().to_string()),
        }
        .map(|js_name| (js_name, opts.js_namespace().map(|(ns, _)| ns.0)));
        for (used, _) in opts.attrs.iter() {
            used.set(true);
        }
        opts.check_used();
        let Some(class) = class else {
            continue;
        };
        types
            .entry(t.ident.unraw().to_string())
            .and_modify(|existing| {
                if existing.as_ref() != Some(&class) {
                    *existing = None;
                }
            })
            .or_insert(Some(class));
    }
    types
}

/// Returns the JS class of the type `path` names, when it is the bare Rust
/// identifier of a type imported by the same `extern "C"` block. Methods,
/// static methods and constructors without a `js_class` then bind to the
/// type's `js_name`, and to its `js_namespace` unless they have their own.
fn block_type_class(
    block_types: &BlockTypes,
    path: &syn::Path,
    js_namespace: &mut Option<Vec<String>>,
) -> Option<String> {
    if path.leading_colon.is_some() || path.segments.len() != 1 {
        return None;
    }
    let (js_name, type_namespace) = block_types
        .get(&path.segments[0].ident.unraw().to_string())?
        .as_ref()?;
    if js_namespace.is_none() {
        js_namespace.clone_from(type_namespace);
    }
    Some(js_name.clone())
}

struct ForeignItemCtx<'a> {
    module: Option<ast::ImportModule>,
    js_namespace: Option<JsNamespace>,
    /// Block-level `slice = ..` / `vec = ..` values inherited by every foreign
    /// function inside the `extern "C"` block. A per-fn or per-arg attribute
    /// overrides each.
    seq_values: SeqValues,
    /// Block-level `experimental_generic_mono` flag inherited by every *generic* foreign
    /// function inside the `extern "C"` block, opting them onto the
    /// per-monomorphisation codegen path. A per-fn `experimental_generic_mono` ORs on
    /// top of this.
    ///
    /// Like the slice mode, this is a no-op where it cannot apply: the
    /// per-mono path requires at least one type parameter, so a non-generic
    /// function in the block keeps the ordinary single-shim path instead of
    /// being rejected. That lets one block hold both generic and non-generic
    /// imports.
    generic_per_mono: bool,
    /// The types imported by the `extern "C"` block, see [`BlockTypes`].
    block_types: &'a BlockTypes,
}

impl<'a> MacroParse<ForeignItemCtx<'a>> for syn::ForeignItem {
    fn macro_parse(
        mut self,
        program: &mut ast::Program,
        ctx: ForeignItemCtx<'a>,
    ) -> Result<(), Diagnostic> {
        let item_opts = {
            let attrs = match self {
                syn::ForeignItem::Fn(ref mut f) => &mut f.attrs,
                syn::ForeignItem::Type(ref mut t) => &mut t.attrs,
                syn::ForeignItem::Static(ref mut s) => &mut s.attrs,
                syn::ForeignItem::Verbatim(v) => {
                    let mut item: syn::ItemStatic =
                        syn::parse(v.into()).expect("only foreign functions/types allowed for now");
                    let item_opts = BindgenAttrs::find(&mut item.attrs)?;
                    let reexport = item_opts.reexport().cloned();
                    let kind = item.convert((program, item_opts, &ctx.module))?;

                    program.imports.push(ast::Import {
                        module: None,
                        js_namespace: None,
                        reexport,
                        kind,
                    });

                    return Ok(());
                }
                _ => panic!("only foreign functions/types allowed for now"),
            };
            BindgenAttrs::find(attrs)?
        };

        // Put the full namespace path in one attribute.
        if ctx.js_namespace.is_some() {
            if let Some((_, spans)) = item_opts.js_namespace() {
                return Err(Diagnostic::span_error(
                    spans[0],
                    "`js_namespace` cannot be set on both an `extern` block and an item \
                     inside it; write the full path on one of them, e.g. \
                     `js_namespace = [\"a\", \"b\"]`",
                ));
            }
        }
        let mut js_namespace = item_opts
            .js_namespace()
            .map(|(s, _)| s)
            .or(ctx.js_namespace)
            .map(|s| s.0);
        let module = ctx.module;
        let block_seq_values = ctx.seq_values;
        let block_generic_per_mono = ctx.generic_per_mono;
        let reexport = item_opts.reexport().cloned();

        // Symbol-form `js_name` on a free imported function only makes sense
        // when there is a containing `js_namespace`, because the macro emits
        // accesses like `<namespace>[Symbol.<x>]`. Without a namespace there
        // is no object to read the symbol-keyed property off, so reject early
        // with a position-specific error.
        if let syn::ForeignItem::Fn(_) = &self {
            let is_method_like = item_opts.method().is_some()
                || item_opts.constructor().is_some()
                || item_opts.static_method_of().is_some()
                || item_opts.getter().is_some()
                || item_opts.setter().is_some();
            if !is_method_like && js_namespace.is_none() {
                if let Some((value, span)) = item_opts.js_name() {
                    if is_computed_key(value) {
                        return Err(Diagnostic::span_error(
                            span,
                            "free imported functions do not support symbols in js_name unless a js_namespace is specified",
                        ));
                    }
                }
            }
        }

        let kind = match self {
            syn::ForeignItem::Fn(f) => f.convert((
                program,
                item_opts,
                &module,
                block_seq_values,
                block_generic_per_mono,
                &mut js_namespace,
                ctx.block_types,
            ))?,
            syn::ForeignItem::Type(t) => {
                t.convert((program, item_opts, &module, js_namespace.as_deref()))?
            }
            syn::ForeignItem::Static(s) => {
                s.convert((program, item_opts, &module, js_namespace.as_deref()))?
            }
            _ => panic!("only foreign functions/types allowed for now"),
        };

        // check for JS keywords

        // We only need to check if there isn't a JS namespace or module. If
        // there is namespace, then we already checked the namespace while
        // parsing. If there is a module, we can rename the import symbol to
        // avoid using keywords.
        let needs_check = js_namespace.is_none() && module.is_none();
        if needs_check {
            match &kind {
                ast::ImportKind::Function(import_function) => match &import_function.kind {
                    ast::ImportFunctionKind::Normal => {
                        if is_non_value_js_keyword(&import_function.function.name) {
                            bail_span!(
                                import_function.rust_name,
                                "Imported function cannot use the JS keyword `{}` as its name.",
                                import_function.function.name
                            );
                        }
                    }
                    // The name of an accessor is checked with its signature.
                    ast::ImportFunctionKind::Accessor(_)
                    | ast::ImportFunctionKind::Method { .. } => {}
                },
                ast::ImportKind::Static(import_static) => {
                    if is_non_value_js_keyword(&import_static.js_name) {
                        bail_span!(
                            import_static.rust_name,
                            "Imported static cannot use the JS keyword `{}` as its name.",
                            import_static.js_name
                        );
                    }
                }
                ast::ImportKind::String(_) => {
                    // static strings don't have JS names, so we don't need to check for JS keywords
                }
                ast::ImportKind::Type(import_type) => {
                    if is_non_value_js_keyword(&import_type.js_name) {
                        bail_span!(
                            import_type.rust_name,
                            "Imported type cannot use the JS keyword `{}` as its name.",
                            import_type.js_name
                        );
                    }
                }
                ast::ImportKind::Enum(_) => {
                    // string enums aren't possible here
                }
                ast::ImportKind::DynamicUnion(_) => {
                    // dynamic unions aren't possible here
                }
            }
        }

        program.imports.push(ast::Import {
            module,
            js_namespace,
            reexport,
            kind,
        });

        Ok(())
    }
}

pub fn module_from_opts(
    program: &mut ast::Program,
    opts: &BindgenAttrs,
) -> Result<Option<ast::ImportModule>, Diagnostic> {
    if let Some(path) = opts.wasm_bindgen() {
        program.wasm_bindgen = path.clone();
    }

    if let Some(path) = opts.js_sys() {
        program.js_sys = path.clone();
    }

    if let Some(path) = opts.wasm_bindgen_futures() {
        program.wasm_bindgen_futures = path.clone();
    }

    let mut errors = Vec::new();
    let module = if let Some((name, span)) = opts.module() {
        if opts.inline_js().is_some() {
            let msg = "cannot specify both `module` and `inline_js`";
            errors.push(Diagnostic::span_error(span, msg));
        }
        if opts.raw_module().is_some() {
            let msg = "cannot specify both `module` and `raw_module`";
            errors.push(Diagnostic::span_error(span, msg));
        }
        Some(ast::ImportModule::Named(name.to_string(), span))
    } else if let Some((name, span)) = opts.raw_module() {
        if opts.inline_js().is_some() {
            let msg = "cannot specify both `raw_module` and `inline_js`";
            errors.push(Diagnostic::span_error(span, msg));
        }
        Some(ast::ImportModule::RawNamed(name.to_string(), span))
    } else if let Some((js, _span)) = opts.inline_js() {
        let i = program.inline_js.len();
        program.inline_js.push(js.to_string());
        Some(ast::ImportModule::Inline(i))
    } else {
        None
    };
    Diagnostic::from_vec(errors)?;
    Ok(module)
}

/// Returns the contents of the `inline_js` snippet an import comes from.
///
/// Every `#[wasm_bindgen]` invocation parses into its own `Program`, so the
/// snippet of each `inline_js` extern block is `ImportModule::Inline(0)`. The
/// index alone therefore can't tell two snippets apart, and shim names hash
/// the snippet contents instead, as `Program::link_function_name` does.
fn inline_js_snippet<'a>(
    program: &'a ast::Program,
    module: &Option<ast::ImportModule>,
) -> Option<&'a str> {
    match module {
        Some(ast::ImportModule::Inline(idx)) => Some(&program.inline_js[*idx]),
        _ => None,
    }
}

/// The parts of an imported function's binding that change the generated JS
/// but not its signature, module or namespace.
struct ImportCallStyle<'a> {
    catch: bool,
    variadic: bool,
    r#final: bool,
    suspending: bool,
    generic_per_mono: bool,
    /// The kind of method, unless this is a plain function or method call.
    method_kind: Option<&'a ast::MethodKind>,
    /// The variable that is read or assigned in place of a call.
    accessor: Option<&'a ast::Accessor>,
    /// The indices of the arguments passed with `slice_to_array`.
    slice_to_array: Vec<usize>,
    /// Every other `slice` / `vec` mode, by argument index.
    seq_modes: Vec<(usize, ast::SeqMode)>,
    /// The JS name, if the shim name can't spell it.
    js_name: Option<&'a String>,
}

/// Written by hand rather than derived so that the `slice` / `vec` modes
/// and an accessor contribute to the hash only when used: shim names of
/// imports predating them stay unchanged. `slice = array` hashes apart from
/// `slice_to_array`, since the two differ on `Clamped` arguments and in
/// validation.
impl Hash for ImportCallStyle<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let Self {
            catch,
            variadic,
            r#final,
            suspending,
            generic_per_mono,
            method_kind,
            accessor,
            slice_to_array,
            seq_modes,
            js_name,
        } = self;
        (
            catch,
            variadic,
            r#final,
            suspending,
            generic_per_mono,
            method_kind,
            slice_to_array,
            js_name,
        )
            .hash(state);
        if !seq_modes.is_empty() {
            seq_modes.hash(state);
        }
        if let Some(accessor) = accessor {
            accessor.hash(state);
        }
    }
}

impl ImportCallStyle<'_> {
    /// Whether this is a plain call, with none of the attributes above.
    fn is_plain(&self) -> bool {
        let Self {
            catch,
            variadic,
            r#final,
            suspending,
            generic_per_mono,
            method_kind,
            accessor,
            slice_to_array,
            seq_modes,
            js_name,
        } = self;
        !(*catch || *variadic || *r#final || *suspending || *generic_per_mono)
            && method_kind.is_none()
            && accessor.is_none()
            && slice_to_array.is_empty()
            && seq_modes.is_empty()
            && js_name.is_none()
    }
}

/// Checks the signature and the options of a `getter` or a `setter` that is
/// no method: a read or an assignment of a variable.
fn validate_accessor(
    accessor: &ast::Accessor,
    opts: &BindgenAttrs,
    sig: &syn::Signature,
    js_ret: Option<&syn::Type>,
    in_module: bool,
    in_namespace: bool,
) -> Result<(), Diagnostic> {
    let what = match accessor {
        ast::Accessor::Getter(_) => "getter",
        ast::Accessor::Setter(_) => "setter",
    };
    if let Some(span) = opts.variadic() {
        return Err(Diagnostic::span_error(
            *span,
            format!("a `{what}` on a free function cannot be `variadic`"),
        ));
    }
    if let Some(asyncness) = &sig.asyncness {
        bail_span!(
            asyncness,
            "a `{}` on a free function cannot be `async`",
            what
        );
    }
    // The import of a module has no object to read a symbol of either.
    if !in_namespace && is_computed_key(accessor.name()) {
        bail_span!(
            sig.ident,
            "a `{}` on a free function does not support symbols unless a js_namespace is specified",
            what
        );
    }
    match accessor {
        ast::Accessor::Getter(_) => {
            if !sig.inputs.is_empty() {
                bail_span!(
                    sig.inputs,
                    "a `getter` on a free function reads a JS variable and takes no arguments"
                );
            }
        }
        ast::Accessor::Setter(name) => {
            if sig.inputs.len() != 1 {
                let msg = "a `setter` on a free function assigns a JS variable and takes \
                           exactly one argument";
                return Err(if sig.inputs.is_empty() {
                    Diagnostic::span_error(sig.paren_token.span.join(), msg)
                } else {
                    err_span!(sig.inputs, "{}", msg)
                });
            }
            let returns = js_ret.is_some_and(
                |ty| !matches!(get_ty(ty), syn::Type::Tuple(tuple) if tuple.elems.is_empty()),
            );
            if returns {
                bail_span!(
                    sig.output,
                    "a `setter` on a free function assigns a JS variable and returns nothing"
                );
            }
            if in_module && !in_namespace {
                bail_span!(
                    sig.ident,
                    "the export `{}` of a module cannot be assigned from outside of it: a \
                     `setter` in a module needs a `js_namespace`, to assign a property of an \
                     object that the module exports",
                    name
                );
            }
        }
    }
    // A global is read and assigned as the binding of its name. In a
    // namespace the name is a property, and in a module an export, either of
    // which may be a keyword or no identifier.
    if !in_module && !in_namespace {
        let name = accessor.name();
        if !is_valid_ident(name) {
            bail_span!(
                sig.ident,
                "a `{}` on a free function names a global variable unless a js_namespace or a \
                 module is specified, and `{}` is not a valid JS identifier",
                what,
                name
            );
        }
        if name == "eval" {
            // It is read as any other binding is.
            if let ast::Accessor::Setter(_) = accessor {
                bail_span!(
                    sig.ident,
                    "a `setter` on a free function cannot assign `eval`, which strict mode JS \
                     does not allow"
                );
            }
        } else if is_js_keyword(name) || name == "await" {
            // `await` is reserved in a module, which most of the glue is.
            bail_span!(
                sig.ident,
                "Imported variable cannot use the JS keyword `{}` as its name.",
                name
            );
        }
    }
    Ok(())
}

/// Get the first type parameter of a generic type, errors on incorrect input.
fn extract_first_ty_param(ty: Option<&syn::Type>) -> Result<Option<syn::Type>, Diagnostic> {
    let t = match ty {
        Some(t) => t,
        None => return Ok(None),
    };
    let path = match *get_ty(t) {
        syn::Type::Path(syn::TypePath {
            attrs: _,
            qself: None,
            ref path,
        }) => path,
        _ => bail_span!(t, "must be Result<...>"),
    };
    let seg = path
        .segments
        .last()
        .ok_or_else(|| err_span!(t, "must have at least one segment"))?;
    let generics = match seg.arguments {
        syn::PathArguments::AngleBracketed(ref t) => t,
        _ => bail_span!(t, "must be Result<...>"),
    };
    let generic = generics
        .args
        .first()
        .ok_or_else(|| err_span!(t, "must have at least one generic parameter"))?;
    let ty = match generic {
        syn::GenericArgument::Type(t) => t,
        other => bail_span!(other, "must be a type parameter"),
    };
    match get_ty(ty) {
        syn::Type::Tuple(t) if t.elems.is_empty() => return Ok(None),
        _ => {}
    }
    Ok(Some(ty.clone()))
}

/// Extract the documentation comments from a Vec of attributes
fn extract_doc_comments(attrs: &[syn::Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter_map(|a| {
            // if the path segments include an ident of "doc" we know this
            // this is a doc comment
            if a.path().segments.iter().any(|s| s.ident == "doc") {
                let tokens = match &a.meta {
                    syn::Meta::Path(_) => None,
                    syn::Meta::List(list) => Some(list.tokens.clone()),
                    syn::Meta::NameValue(name_value) => Some(name_value.value.to_token_stream()),
                };

                Some(
                    // We want to filter out any Puncts so just grab the Literals
                    tokens.into_iter().flatten().filter_map(|t| match t {
                        TokenTree::Literal(lit) => {
                            let quoted = lit.to_string();
                            Some(try_unescape(&quoted).unwrap_or(quoted))
                        }
                        _ => None,
                    }),
                )
            } else {
                None
            }
        })
        //Fold up the [[String]] iter we created into Vec<String>
        .fold(vec![], |mut acc, a| {
            acc.extend(a);
            acc
        })
}

// Unescapes a quoted string. char::escape_debug() was used to escape the text.
fn try_unescape(mut s: &str) -> Option<String> {
    s = s.strip_prefix('"').unwrap_or(s);
    s = s.strip_suffix('"').unwrap_or(s);
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let c = chars.next()?;
            match c {
                't' => result.push('\t'),
                'r' => result.push('\r'),
                'n' => result.push('\n'),
                '\\' | '\'' | '"' => result.push(c),
                'u' => {
                    if chars.next() != Some('{') {
                        return None;
                    }
                    let (c, next) = unescape_unicode(&mut chars)?;
                    result.push(c);
                    if next != '}' {
                        return None;
                    }
                }
                _ => return None,
            }
        } else {
            result.push(c);
        }
    }
    Some(result)
}

fn unescape_unicode(chars: &mut Chars) -> Option<(char, char)> {
    let mut value = 0;
    for (i, c) in chars.enumerate() {
        match (i, c.to_digit(16)) {
            (0..=5, Some(num)) => value = (value << 4) | num,
            (1.., None) => return Some((char::from_u32(value)?, c)),
            _ => break,
        }
    }
    None
}

/// Extracts the last ident from the path
/// If generics is enabled, generics are validated
fn extract_path_ident(path: &syn::Path, allow_generics: bool) -> Result<Ident, Diagnostic> {
    for segment in path.segments.iter() {
        match &segment.arguments {
            syn::PathArguments::None => {}
            syn::PathArguments::AngleBracketed(_) => {
                if !allow_generics {
                    bail_span!(
                        path,
                        "paths with type parameters are not supported in this position"
                    )
                }
            }
            syn::PathArguments::Parenthesized(_) => {
                bail_span!(path, "parenthesized paths are not supported yet")
            }
        }
    }

    match path.segments.last() {
        Some(value) => Ok(value.ident.clone()),
        None => {
            bail_span!(path, "empty idents are not supported");
        }
    }
}

fn bail_generic_unsupported(span: impl Spanned + ToTokens) -> Result<(), Diagnostic> {
    bail_span!(span, "unsupported in wasm-bindgen generics");
}

/// `?Sized` is allowed only on `experimental_generic_mono` imports, where a
/// parameter is only ever named behind a reference (`key: &Q`).
fn validate_generic_type_param_bound(
    bound: &syn::TypeParamBound,
    allow_maybe: bool,
) -> Result<(), Diagnostic> {
    match bound {
        syn::TypeParamBound::Trait(trait_bound) => {
            // Higher-ranked trait bounds (for<'a>) are now supported
            if let Some(question) = &trait_bound.maybe {
                if !allow_maybe {
                    bail_generic_unsupported(question)?;
                }
            }
        }
        syn::TypeParamBound::Lifetime(_) => {
            // Lifetime bounds (e.g., T: 'a) are now supported
        }
        syn::TypeParamBound::Verbatim(_) => {}
        _ => {}
    }
    Ok(())
}

/// Validates generic type parameters and their bounds both for inline parameters and where clauses.
/// Bails for const params. Lifetimes are supported via hoisting.
fn validate_generics(generics: &syn::Generics, allow_maybe: bool) -> Result<(), Diagnostic> {
    if let Some(where_clause) = &generics.where_clause {
        for predicate in &where_clause.predicates {
            match predicate {
                syn::WherePredicate::Type(predicate_type) => {
                    // Lifetime bounds on types (for<'a>) are now supported
                    predicate_type.bounds.iter().try_for_each(|bound| {
                        validate_generic_type_param_bound(bound, allow_maybe)
                    })?;
                }
                syn::WherePredicate::Lifetime(_) => {
                    // Lifetime bounds (e.g., 'a: 'b) are now supported
                }
                _ => bail_generic_unsupported(predicate)?,
            }
        }
    }

    for param in &generics.params {
        match param {
            syn::GenericParam::Lifetime(_) => {
                // Lifetimes are now supported via hoisting
            }
            syn::GenericParam::Type(type_param) => {
                type_param
                    .bounds
                    .iter()
                    .try_for_each(|bound| validate_generic_type_param_bound(bound, allow_maybe))?;
            }
            syn::GenericParam::Const(const_param) => bail_generic_unsupported(const_param)?,
        }
    }

    Ok(())
}

pub fn reset_attrs_used() {
    ATTRS.with(|state| {
        state.parsed.set(0);
        state.checks.set(0);
        state.unused_attrs.borrow_mut().clear();
        state.conflicting_attrs.borrow_mut().clear();
    })
}

/// Emits the unused attribute errors and warnings, and the warnings about
/// conflicting options.
pub fn check_unused_attrs(tokens: &mut TokenStream) {
    ATTRS.with(|state| {
        assert_eq!(state.parsed.get(), state.checks.get());
        let unused_attrs = &*state.unused_attrs.borrow();
        if !unused_attrs.is_empty() {
            let unused_attrs = unused_attrs.iter().map(|UnusedState { error, ident }| {
                if *error {
                    let text = format!("invalid attribute {ident} in this position");
                    quote::quote_spanned! { ident.span() => ::core::compile_error!(#text); }
                } else {
                    quote::quote! { let #ident: (); }
                }
            });
            tokens.extend(quote::quote! {
                // Anonymous scope to prevent name clashes.
                const _: () = {
                    #(#unused_attrs)*
                };
            });
        }
        for ConflictState { ignored, used } in &*state.conflicting_attrs.borrow() {
            let note = format!(
                "`{ignored}` conflicts with `{used}` and is ignored; \
                 conflicting options will be an error in the next major version"
            );
            tokens.extend(quote::quote_spanned! { ignored.span() =>
                const _: () = {
                    #[deprecated(note = #note)]
                    const fn #ignored() {}
                    #ignored();
                };
            });
        }
    })
}

/// Picks the operation kind from the `this`, `getter`, `setter` and
/// `indexing_*` options, and records a warning for each of them that is
/// ignored. If more than one is set, the last one in this order is used.
// TODO(next major): make conflicting options an error instead.
fn operation_kind(opts: &BindgenAttrs) -> ast::OperationKind {
    let (kind, conflicts) = pick_operation_kind(opts);
    ATTRS.with(|state| state.conflicting_attrs.borrow_mut().extend(conflicts));
    kind
}

/// Records a warning for a `getter` and for a `setter` on a `constructor`,
/// which calls the class whatever they name.
fn warn_accessor_on_constructor(opts: &BindgenAttrs) {
    let mut conflicts = Vec::<ConflictState>::new();
    for (_, attr) in &opts.attrs {
        let (name, span) = match attr {
            BindgenAttr::Getter(span, _) => ("getter", span),
            BindgenAttr::Setter(span, _) => ("setter", span),
            _ => continue,
        };
        if !conflicts.iter().any(|conflict| conflict.ignored == name) {
            conflicts.push(ConflictState {
                ignored: Ident::new(name, *span),
                used: "constructor",
            });
        }
    }
    ATTRS.with(|state| state.conflicting_attrs.borrow_mut().extend(conflicts));
}

/// Like [`operation_kind`], but returns the ignored options instead of
/// recording warnings for them.
fn pick_operation_kind(opts: &BindgenAttrs) -> (ast::OperationKind, Vec<ConflictState>) {
    // The first use of each option that is set, with its rank in the order
    // above.
    let mut found = Vec::new();
    let mut winner = None;
    for (used, attr) in &opts.attrs {
        let (rank, name, span, kind) = match attr {
            BindgenAttr::This(span) => (0, "this", span, ast::OperationKind::RegularThis),
            BindgenAttr::Getter(span, property) => (
                1,
                "getter",
                span,
                ast::OperationKind::Getter(property.clone()),
            ),
            BindgenAttr::Setter(span, property) => (
                2,
                "setter",
                span,
                ast::OperationKind::Setter(property.clone()),
            ),
            BindgenAttr::IndexingGetter(span) => (
                3,
                "indexing_getter",
                span,
                ast::OperationKind::IndexingGetter,
            ),
            BindgenAttr::IndexingSetter(span) => (
                4,
                "indexing_setter",
                span,
                ast::OperationKind::IndexingSetter,
            ),
            BindgenAttr::IndexingDeleter(span) => (
                5,
                "indexing_deleter",
                span,
                ast::OperationKind::IndexingDeleter,
            ),
            _ => continue,
        };
        // As with the other options, only the first use of each one is read,
        // so a repeat stays unused.
        if !found.iter().any(|&(r, _, _)| r == rank) {
            used.set(true);
            if winner.as_ref().map_or(true, |&(r, _, _)| rank > r) {
                winner = Some((rank, name, kind));
            }
            found.push((rank, name, *span));
        }
    }
    let Some((rank, used, kind)) = winner else {
        return (ast::OperationKind::Regular, Vec::new());
    };
    let conflicts = found
        .into_iter()
        .filter(|&(r, _, _)| r != rank)
        .map(|(_, name, span)| ConflictState {
            ignored: Ident::new(name, span),
            used,
        })
        .collect();
    (kind, conflicts)
}

pub fn link_to(opts: BindgenAttrs) -> Result<ast::LinkToModule, Diagnostic> {
    let mut program = ast::Program::default();
    let module = module_from_opts(&mut program, &opts)?.ok_or_else(|| {
        Diagnostic::span_error(Span::call_site(), "`link_to!` requires a module.")
    })?;
    if let ast::ImportModule::Named(p, s) | ast::ImportModule::RawNamed(p, s) = &module {
        if !p.starts_with("./") && !p.starts_with("../") && !p.starts_with('/') {
            return Err(Diagnostic::span_error(
                *s,
                "`link_to!` does not support module paths.",
            ));
        }
    }
    opts.enforce_used()?;
    program.linked_modules.push(module);
    Ok(ast::LinkToModule(program))
}

fn main(program: &ast::Program, mut f: ItemFn, tokens: &mut TokenStream) -> Result<(), Diagnostic> {
    if f.sig.ident != "main" {
        bail_span!(&f.sig.ident, "the main function has to be called main");
    }
    if let Some(constness) = f.sig.constness {
        bail_span!(&constness, "the main function cannot be const");
    }
    if !f.sig.generics.params.is_empty() {
        bail_span!(&f.sig.generics, "the main function cannot have generics");
    }
    if !f.sig.inputs.is_empty() {
        bail_span!(&f.sig.inputs, "the main function cannot have arguments");
    }

    let r#return = f.sig.output;
    f.sig.output = ReturnType::Default;
    let body = f.block.as_ref();

    let wasm_bindgen = &program.wasm_bindgen;
    let wasm_bindgen_futures = &program.wasm_bindgen_futures;
    let js_sys = &program.js_sys;
    let futures = if ast::use_js_sys_futures() {
        quote::quote! { #js_sys::futures }
    } else {
        quote::quote! { #wasm_bindgen_futures }
    };

    if f.sig.asyncness.take().is_some() {
        *f.block = syn::parse2(quote::quote! {
                {
                    async fn __wasm_bindgen_generated_main() #r#return #body
                    #futures::spawn_local(
                        async move {
                            use #wasm_bindgen::__rt::Main;
                            let __ret = __wasm_bindgen_generated_main();
                            (&mut &mut &mut #wasm_bindgen::__rt::MainWrapper(Some(__ret.await))).__wasm_bindgen_main()
                        },
                    )
                }
            })
            .unwrap();
    } else {
        *f.block = syn::parse2(quote::quote! {
            {
                fn __wasm_bindgen_generated_main() #r#return #body
                use #wasm_bindgen::__rt::Main;
                let __ret = __wasm_bindgen_generated_main();
                (&mut &mut &mut #wasm_bindgen::__rt::MainWrapper(Some(__ret))).__wasm_bindgen_main()
            }
        })
        .unwrap();
    }

    f.to_tokens(tokens);

    Ok(())
}

fn last_segment_is(ty: &syn::Type, name: &str) -> bool {
    match get_ty(ty) {
        syn::Type::Path(syn::TypePath {
            qself: None, path, ..
        }) => path.segments.last().is_some_and(|seg| seg.ident == name),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_try_unescape() {
        use super::try_unescape;
        assert_eq!(try_unescape("hello").unwrap(), "hello");
        assert_eq!(try_unescape("\"hello").unwrap(), "hello");
        assert_eq!(try_unescape("hello\"").unwrap(), "hello");
        assert_eq!(try_unescape("\"hello\"").unwrap(), "hello");
        assert_eq!(try_unescape("hello\\\\").unwrap(), "hello\\");
        assert_eq!(try_unescape("hello\\n").unwrap(), "hello\n");
        assert_eq!(try_unescape("hello\\u"), None);
        assert_eq!(try_unescape("hello\\u{"), None);
        assert_eq!(try_unescape("hello\\u{}"), None);
        assert_eq!(try_unescape("hello\\u{0}").unwrap(), "hello\0");
        assert_eq!(try_unescape("hello\\u{000000}").unwrap(), "hello\0");
        assert_eq!(try_unescape("hello\\u{0000000}"), None);
    }

    /// Whether an `is_type_of` with this value is a test in JS, with the
    /// number of its alternatives, and not a Rust expression.
    fn type_test_alternatives(value: proc_macro2::TokenStream) -> Option<usize> {
        use super::{ast, BindgenAttr, BindgenAttrs};

        let attrs: BindgenAttrs = syn::parse2(quote::quote! { is_type_of = #value, final })
            .unwrap_or_else(|e| panic!("`{value}`: {e}"));
        assert_eq!(attrs.attrs.len(), 2, "`{value}`");
        match &attrs.attrs[0].1 {
            BindgenAttr::IsTypeOf(_, ast::IsTypeOf::Test(test)) => Some(test.alternatives.len()),
            BindgenAttr::IsTypeOf(_, ast::IsTypeOf::Expr(_)) => None,
            _ => panic!("`{value}`"),
        }
    }

    /// The test in JS that an `is_type_of` with this value is, as it is
    /// written in source, with each property as its name and its type.
    fn type_test_properties(value: &str) -> syn::Result<Vec<(String, String)>> {
        use super::{ast, BindgenAttr, BindgenAttrs};

        let attrs: BindgenAttrs = syn::parse_str(&format!("is_type_of = {value}"))?;
        let BindgenAttr::IsTypeOf(_, ast::IsTypeOf::Test(test)) = &attrs.attrs[0].1 else {
            panic!("`{value}` is no test");
        };
        let member = |member: &ast::TypeTestMember| match member {
            ast::TypeTestMember::Any => "any".to_string(),
            ast::TypeTestMember::Literal(ast::TypeTestValue::String(s)) => format!("{s:?}"),
            ast::TypeTestMember::Literal(ast::TypeTestValue::Number(n)) => n.clone(),
            ast::TypeTestMember::Literal(ast::TypeTestValue::Bool(b)) => b.to_string(),
            ast::TypeTestMember::Literal(ast::TypeTestValue::Null) => "null".to_string(),
            ast::TypeTestMember::String => "string".to_string(),
            ast::TypeTestMember::Number => "number".to_string(),
            ast::TypeTestMember::Boolean => "boolean".to_string(),
            ast::TypeTestMember::BigInt => "bigint".to_string(),
            ast::TypeTestMember::Array => "any[]".to_string(),
            ast::TypeTestMember::Class(class) => {
                let path = quote::ToTokens::to_token_stream(&class.0);
                path.to_string().replace(' ', "")
            }
        };
        Ok(test
            .alternatives
            .iter()
            .flat_map(|alternative| &alternative.properties)
            .map(|property| {
                let members: Vec<_> = property.members.iter().map(member).collect();
                (property.name.clone(), members.join(" | "))
            })
            .collect())
    }

    /// The class of each alternative of the test in JS that an `is_type_of`
    /// with this value is, as it is written.
    fn type_test_classes(value: &str) -> Vec<Option<String>> {
        use super::{ast, BindgenAttr, BindgenAttrs};

        let attrs: BindgenAttrs = syn::parse_str(&format!("is_type_of = {value}"))
            .unwrap_or_else(|e| panic!("`{value}`: {e}"));
        let BindgenAttr::IsTypeOf(_, ast::IsTypeOf::Test(test)) = &attrs.attrs[0].1 else {
            panic!("`{value}` is no test");
        };
        let written = |class: &ast::TypeTestClass| {
            let path = quote::ToTokens::to_token_stream(&class.0);
            path.to_string().replace(' ', "")
        };
        test.alternatives
            .iter()
            .map(|alternative| alternative.class.as_ref().map(written))
            .collect()
    }

    /// Asserts the properties of each test, and the error of each value that
    /// is none.
    fn assert_type_tests(tests: &[(&str, &[(&str, &str)])], errors: &[(&str, &str)]) {
        for (value, expected) in tests {
            let properties =
                type_test_properties(value).unwrap_or_else(|e| panic!("`{value}`: {e}"));
            let properties: Vec<_> = properties
                .iter()
                .map(|(name, type_)| (&**name, &**type_))
                .collect();
            assert_eq!(properties, *expected, "`{value}`");
        }
        for (value, error) in errors {
            match type_test_properties(value) {
                Ok(_) => panic!("`{value}` is a test"),
                Err(e) => assert_eq!(e.to_string(), *error, "`{value}`"),
            }
        }
    }

    #[test]
    fn is_type_of_test_or_expression() {
        use quote::quote;

        // A path alone, a closure, a block and whatever else is no `|` chain
        // of paths and object types is the Rust expression it has always
        // been.
        for expr in [
            quote! { JsValue::is_object },
            quote! { JsValue::is_string },
            quote! { Array::is_array },
            quote! { is_object },
            quote! { checks.is_object },
            quote! { |_| false },
            quote! { |v| v.is_bigint() },
            quote! { |v| v.as_f64().is_some() },
            quote! { |v| v.as_bool().is_some() },
            quote! { |value| value.as_f64().is_some_and(|n| n > 0.0) },
            quote! { |value| value.is_string() | value.is_symbol() },
            quote! { |v| a | b },
            quote! { |v| { a } },
            quote! { move |v| check },
            quote! { (CHECKS[0]) },
            quote! { CHECKS[0] },
            quote! { checks::CHECKS[0] },
            quote! { checks()[0] },
            // An array is one too, where it is not all of an alternative.
            quote! { [JsValue::is_object, JsValue::is_string][0] },
            quote! { [check][0] },
            quote! { [check; 1][0] },
            quote! { [a, b].into_iter().next().unwrap() },
            quote! { a || b },
            quote! { a & b },
            quote! { a & b & {} },
            quote! { if a { b } else { c } },
            // Braces that start with no property are a block.
            quote! { { checks::check } },
            quote! { { let check = a; check } },
            quote! { { check? } },
            quote! { { check?; other } },
            quote! { { self.check } },
            quote! { { true || check } },
            quote! { { check as fn(&JsValue) -> bool } },
            quote! { { 1 } },
            quote! { { 'a: loop { break 'a check } } },
            quote! { { CHECKS[1] } },
            quote! { unsafe { CHECK } },
            quote! { check & { other::check } },
            quote! { check | { other::check } },
            quote! { Check { a: b } },
            quote! { a | Check { b: c } },
            // A path has no `.`, and what has one is no test by its
            // alternatives alone.
            quote! { checks.a | checks.b },
            quote! { checks.a & {} },
            // Nor is a comparison the type arguments of a path.
            quote! { a < b },
            quote! { a < b | c },
            quote! { Checks::<JsValue>::CHECK },
        ] {
            assert_eq!(type_test_alternatives(expr.clone()), None, "`{expr}`");
        }

        for (test, alternatives) in [
            (quote! { {} }, 1),
            (quote! { { body: any, bodyUsed: unknown } }, 1),
            (quote! { { kind: "ok" } }, 1),
            (quote! { { "kind": "ok" } }, 1),
            // A name is any word: a keyword of Rust or of JS, and what is a
            // literal or a type in either.
            (quote! { { true: any } }, 1),
            (quote! { { false: 1 } }, 1),
            (quote! { { null: any } }, 1),
            (quote! { { type: any } }, 1),
            (quote! { { self: any } }, 1),
            (quote! { { fn: "a" } }, 1),
            (quote! { { move: any } }, 1),
            (quote! { { in: null } }, 1),
            (quote! { { _: any } }, 1),
            (quote! { { any: any } }, 1),
            (quote! { { string: any } }, 1),
            (quote! { { undefined: any } }, 1),
            (quote! { { readonly: any } }, 1),
            (quote! { Foo & { true: any } | { false: 1 } }, 2),
            // A name alone is a property too, which is what a block that is
            // a name alone is read as.
            (quote! { { body } }, 1),
            (quote! { { body, bodyUsed } }, 1),
            (quote! { { body; bodyUsed; } }, 1),
            (quote! { { body, kind: "ok" } }, 1),
            (quote! { { "$ref" } }, 1),
            (quote! { { true } }, 1),
            (quote! { { type, fn } }, 1),
            (quote! { check & { other } }, 1),
            (quote! { check | { other } }, 2),
            (quote! { DOMException & {} }, 1),
            (quote! { DOMException & { name: "AbortError" } }, 1),
            (
                quote! { self::DOMException & { name: "AbortError", code: 20, } },
                1,
            ),
            (
                quote! { temporal::Duration & { sign: -1 } | js_sys::Date },
                2,
            ),
            (quote! { TypeError | RangeError }, 2),
            (quote! { a::b | c }, 2),
            (quote! { {} | {} }, 2),
            (quote! { check | {} }, 2),
            (
                quote! { a::b::C | { d: any } | E & { f: 1.5; "g-h": null; type: true; } },
                3,
            ),
            (quote! { js_sys::Array<JsString> | Map<K, V> & {} }, 2),
            (quote! { Checks::<JsValue>::Check & {} }, 1),
        ] {
            assert_eq!(
                type_test_alternatives(test.clone()),
                Some(alternatives),
                "`{test}`"
            );
        }

        // What follows an object type with a property is of a test, and so
        // is what follows a `|` after an alternative.
        const ALTERNATIVE: &str =
            "expected a JS class, an object type, or both as `Class & { .. }`";
        const AFTER_OR: &str = "expected a JS class or an object type after `|`";
        const LITERAL_NAME: &str = "a property name is an identifier or a string literal";
        const JS_PATH: &str =
            "a class is the Rust path of an imported type, `a::B`, and not its name in JS";
        const INTERSECTION: &str =
            "the only intersection supported is a class and then an object type, \
             `Class & { .. }`";
        assert_type_tests(
            &[],
            &[
                ("{ a: any } |", AFTER_OR),
                ("Foo |", AFTER_OR),
                ("Foo & { a: any } |", AFTER_OR),
                ("{ a: any } | (Foo)", ALTERNATIVE),
                ("{ a: any } | \"b\"", ALTERNATIVE),
                ("{ a: any } & Foo", INTERSECTION),
                ("Foo & { a: any } & { b: any }", INTERSECTION),
                (
                    "{ a: any } | Foo &",
                    "expected an object type after `&`: \
                     the only intersection supported is `Class & { .. }`",
                ),
                (
                    "{ a: any } | Foo { b: any }",
                    "expected `&` between a class and an object type, as in `Class & { .. }`",
                ),
                (
                    "{ a: any }[]",
                    "an array type is not supported here: an alternative is a JS class, \
                     an object type, or both as `Class & { .. }`",
                ),
                ("{ a: any } | true", ALTERNATIVE),
                ("false & { a: any }", ALTERNATIVE),
                ("fn | { a: any }", ALTERNATIVE),
                (
                    "{ a: any } | Foo::",
                    "unexpected end of input, expected identifier",
                ),
                // A class has no name in JS.
                ("{ a: any } | Foo.", JS_PATH),
                ("{ a: any } | a.B", JS_PATH),
                ("Temporal.Duration & { sign: 1 }", JS_PATH),
                ("a::b.C & { d: 1 }", JS_PATH),
                ("globalThis.Foo | { a: any }", JS_PATH),
                // No block of Rust starts with a literal and a `:`.
                ("{ 1: any }", LITERAL_NAME),
                ("{ 'a': any }", LITERAL_NAME),
                ("{ 1?: any }", LITERAL_NAME),
                ("{ 1.5: 1, b: any } | Foo", LITERAL_NAME),
                ("{ b\"a\": any }", LITERAL_NAME),
                // The list of properties in brackets that a test once was.
                (
                    "[a]",
                    "a test in JS is written as a type, such as `{ name: any }`",
                ),
                (
                    "[]",
                    "a test in JS is written as a type, such as `{ name: any }`",
                ),
                (
                    "[a = 1] | Foo",
                    "a test in JS is written as a type, such as `{ name: any }`",
                ),
                (
                    "[a] & { b: any }",
                    "a test in JS is written as a type, such as `{ name: any }`",
                ),
                (
                    "[a], final",
                    "a test in JS is written as a type, such as `{ name: any }`",
                ),
            ],
        );

        // A word that is a type in TypeScript is no class of an alternative,
        // and a path is.
        for word in [
            "any",
            "unknown",
            "string",
            "number",
            "boolean",
            "bigint",
            "symbol",
            "object",
            "function",
            "undefined",
            "never",
            "void",
            "null",
        ] {
            let error = format!(
                "`{word}` is not a class: an imported type of that name \
                 is written as a path, such as `self::{word}`"
            );
            for value in [
                format!("{word} | {{ a: any }}"),
                format!("{{ a: any }} | {word}"),
                format!("{word} & {{}}"),
                format!("Foo | {word}"),
            ] {
                assert_type_tests(&[], &[(&value, &error)]);
            }
            let classes = format!("{{ a: any }} | self::{word} | {word}::Foo & {{}} | {word}<Foo>");
            assert_eq!(
                type_test_classes(&classes),
                [
                    None,
                    Some(format!("self::{word}")),
                    Some(format!("{word}::Foo")),
                    Some(format!("{word}<Foo>")),
                ],
                "{classes}"
            );
        }
    }

    #[test]
    fn is_type_of_class_is_a_path() {
        // A class is the path of a type as Rust has it, with or without
        // type arguments, which are of no class.
        for (value, classes) in [
            ("Foo & {}", &["Foo"][..]),
            ("Foo | Bar", &["Foo", "Bar"]),
            ("js_sys::Date & { a: 1 }", &["js_sys::Date"]),
            (
                "::js_sys::Date | self::Date",
                &["::js_sys::Date", "self::Date"],
            ),
            (
                "super::a::Foo | crate::Foo",
                &["super::a::Foo", "crate::Foo"],
            ),
            ("Self & {}", &["Self"]),
            (
                "js_sys::Array<JsString> | Map<K, V> & {}",
                &["js_sys::Array<JsString>", "Map<K,V>"],
            ),
            ("a::B::<C> & {}", &["a::B::<C>"]),
            // A name of Rust is raw where it is a keyword, and a name of JS
            // is none of a class.
            ("r#type & {}", &["r#type"]),
            ("r#mod::r#fn | default", &["r#mod::r#fn", "default"]),
            ("eval | class::new", &["eval", "class::new"]),
        ] {
            let found = type_test_classes(value);
            let found: Vec<_> = found.iter().map(|class| class.as_deref()).collect();
            let classes: Vec<_> = classes.iter().copied().map(Some).collect();
            assert_eq!(found, classes, "{value}");
        }
        assert_eq!(
            type_test_classes("{} | Foo & { a: 1 }"),
            [None, Some("Foo".into())]
        );
    }

    /// What an item under `#[wasm_bindgen]` expands to.
    fn expand_item(attr: proc_macro2::TokenStream, item: proc_macro2::TokenStream) -> String {
        match crate::expand(attr, item) {
            Ok(tokens) => tokens.to_string(),
            Err(error) => panic!("{}", quote::quote! { #error }),
        }
    }

    #[test]
    fn is_type_of_class_of_an_imported_type() {
        use quote::quote;

        let count = |tokens: &str, of: &str| tokens.matches(of).count();
        let block = quote! {
            extern "C" {
                type Foo;
                #[wasm_bindgen(js_namespace = a, js_name = B)]
                type Bar<T>;
            }
        };

        // An imported type has its class in a constant and nothing more.
        for attr in [
            quote! {},
            quote! { module = "foo" },
            quote! { raw_module = "./foo.js" },
        ] {
            let tokens = expand_item(attr, block.clone());
            assert_eq!(count(&tokens, "ImportedClass for"), 2);
            assert_eq!(count(&tokens, "const CLASS"), 2);
            assert_eq!(count(&tokens, "fn linked"), 0);
            assert_eq!(count(&tokens, "__wbindgen_keep_"), 0);
        }
        // One whose JS is in its program has what keeps the program linked.
        let tokens = expand_item(quote! { inline_js = "export class Foo {}" }, block);
        assert_eq!(count(&tokens, "ImportedClass for"), 2);
        assert_eq!(count(&tokens, "fn linked"), 4);

        // A test that names classes reads each where it is written, and its
        // shim is of where that is.
        let tokens = expand_item(
            quote! { module = "foo" },
            quote! {
                extern "C" {
                    #[wasm_bindgen(is_type_of = js_sys::Date & { a: any } | super::Foo<T> | { b: 1 })]
                    type Stamped;
                    #[wasm_bindgen(is_type_of = { a: any })]
                    type Plain;
                }
            },
        );
        let class = |path: &str| format!("< {path} as wasm_bindgen :: __rt :: ImportedClass >");
        assert_eq!(count(&tokens, &class("js_sys :: Date")), 3);
        assert_eq!(count(&tokens, &class("super :: Foo < T >")), 3);
        assert_eq!(count(&tokens, "__wbindgen_keep_"), 1);
        assert_eq!(count(&tokens, "link_name"), 1);
        // A type has its class whatever its own test is.
        assert_eq!(count(&tokens, "ImportedClass for"), 2);
        assert_eq!(
            count(&tokens, "const CLASS : & 'static [u8] = b\"\""),
            0,
            "{tokens}"
        );

        // And so does one that names them in the types of its properties.
        let tokens = expand_item(
            quote! {},
            quote! {
                extern "C" {
                    #[wasm_bindgen(is_type_of = Foo & { at: js_sys::Date | string, by: any[] | super::Foo<T> })]
                    type Stamped;
                    #[wasm_bindgen(is_type_of = { a: string | number })]
                    type Plain;
                }
            },
        );
        assert_eq!(count(&tokens, &class("Foo")), 3);
        assert_eq!(count(&tokens, &class("js_sys :: Date")), 3);
        assert_eq!(count(&tokens, &class("super :: Foo < T >")), 3);
        assert_eq!(count(&tokens, "__wbindgen_keep_"), 1);
        assert_eq!(count(&tokens, "link_name"), 1);

        // And the test of a variant of a dynamic union, beside its enum. Its
        // shim is declared where the variant is read, of the ABI and of a
        // value.
        let tokens = expand_item(
            quote! {},
            quote! {
                pub enum Union {
                    #[wasm_bindgen(is_type_of = Foo & {} | { at: js_sys::Date })]
                    A(JsValue),
                    #[wasm_bindgen(is_type_of = { a: string })]
                    B(JsValue),
                    C(String),
                }
            },
        );
        assert_eq!(count(&tokens, &class("Foo")), 3);
        assert_eq!(count(&tokens, &class("js_sys :: Date")), 3);
        assert_eq!(count(&tokens, "__wbindgen_keep_"), 1);
        assert_eq!(count(&tokens, "link_name"), 2);

        // Under the `cfg` of its type, a class is in the description of the
        // program only where the type is.
        let tokens = expand_item(
            quote! {},
            quote! {
                extern "C" {
                    #[cfg(feature = "a")]
                    #[cfg_attr(b, cfg(c))]
                    #[wasm_bindgen(is_type_of = Foo & { a: Foo })]
                    type Gated;
                }
            },
        );
        let cfg = "cfg (all (feature = \"a\" , any (not (b) , c)))";
        let absent = "cfg (not (all (feature = \"a\" , any (not (b) , c))))";
        assert_eq!(count(&tokens, &format!("# [{cfg}] const CLASS")), 2);
        assert_eq!(count(&tokens, &format!("# [{absent}] const CLASS")), 2);
        // Which for the test of a variant is that of its enum.
        let tokens = expand_item(
            quote! {},
            quote! {
                #[cfg(feature = "a")]
                #[cfg_attr(b, cfg(c))]
                pub enum Gated {
                    #[wasm_bindgen(is_type_of = Foo & { a: Foo })]
                    A(JsValue),
                    B(JsValue),
                }
            },
        );
        assert_eq!(count(&tokens, &format!("# [{cfg}] const CLASS")), 2);
        assert_eq!(count(&tokens, &format!("# [{absent}] const CLASS")), 2);
    }

    #[test]
    fn is_type_of_properties() {
        const PROPERTY: &str = "expected a property, `name: type`";
        const TYPE: &str = "expected the type of a property: a literal, `any`, `string`, \
                            `number`, `boolean`, `bigint`, `any[]` or a JS class";
        const TUPLE: &str = "a tuple type is not supported: an array is `any[]` or `unknown[]`";
        const PARENTHESES: &str = "parentheses are not supported: the type of a property is a \
                                   union of literals, `any`, `string`, `number`, `boolean`, \
                                   `bigint`, `any[]` and JS classes";
        const ARRAY: &str = "what an array holds is not tested: an array is `any[]` or `unknown[]`";
        const AFTER_NAME: &str = "expected `: type`, `,` or `;` after the name of a property";
        const OPTIONAL: &str = "a property that may be absent, `name?: type`, is not supported";
        const ANY: &str = "`any` and `unknown` are every value, so the rest of a union with one \
                     tests nothing: write `any` alone";
        const STRING: &str = "a string in a test is written `\"..\"`, as it is in TypeScript";
        const TWICE: &str = "the property `a` is given twice: \
                             a property is read once, and what it may hold is one union";

        assert_type_tests(
            &[
                ("{}", &[]),
                ("Foo & {}", &[]),
                (
                    "{ a: any, b: unknown, c: \"x\", d: 1, e: -1.5, f: true, g: false, h: null }",
                    &[
                        ("a", "any"),
                        ("b", "any"),
                        ("c", "\"x\""),
                        ("d", "1"),
                        ("e", "-1.5"),
                        ("f", "true"),
                        ("g", "false"),
                        ("h", "null"),
                    ],
                ),
                // A union is of its members in the order they are written.
                (
                    "{ a: \"x\" | \"y\", b: 1 | \"1\" | true | null | -0.5 | \"x\" | 1 }",
                    &[
                        ("a", "\"x\" | \"y\""),
                        ("b", "1 | \"1\" | true | null | -0.5 | \"x\" | 1"),
                    ],
                ),
                // A name that is a keyword of Rust or of JS is a name, and
                // one that is no identifier is a string.
                (
                    "{ type: any, class: 0x10, \"content-type\": any, \"quo\\\"te\": \"a\\\\b\" }",
                    &[
                        ("type", "any"),
                        ("class", "16"),
                        ("content-type", "any"),
                        ("quo\"te", "\"a\\\\b\""),
                    ],
                ),
                // The properties end in `,` or `;`, the last one or not.
                ("{ a: any; b: 1 }", &[("a", "any"), ("b", "1")]),
                ("{ a: any; b: 1; }", &[("a", "any"), ("b", "1")]),
                ("{a:any,b:1;c:2,}", &[("a", "any"), ("b", "1"), ("c", "2")]),
                (
                    "Foo & { a: any } | { b: 1 | 2 } | a::B",
                    &[("a", "any"), ("b", "1 | 2")],
                ),
                // A property is one of an object type, and of each that
                // names it.
                ("{ a: 1 } | { a: 2 }", &[("a", "1"), ("a", "2")]),
                // A name alone is a property that only has to be there.
                ("{ a }", &[("a", "any")]),
                ("{ a, b }", &[("a", "any"), ("b", "any")]),
                ("{ a; b; }", &[("a", "any"), ("b", "any")]),
                ("{ a: any, b }", &[("a", "any"), ("b", "any")]),
                (
                    "{ a, b: 1 | 2, \"c-d\", e: any; }",
                    &[("a", "any"), ("b", "1 | 2"), ("c-d", "any"), ("e", "any")],
                ),
                ("{ \"$ref\" }", &[("$ref", "any")]),
                (
                    "{ type, in, true, null }",
                    &[
                        ("type", "any"),
                        ("in", "any"),
                        ("true", "any"),
                        ("null", "any"),
                    ],
                ),
                ("Foo & { a } | { b }", &[("a", "any"), ("b", "any")]),
            ],
            &[
                ("{ a: any, b = 1 }", AFTER_NAME),
                ("{ a: any, b(): any }", AFTER_NAME),
                ("{ a: any, b:: c }", AFTER_NAME),
                ("{ a, b c }", AFTER_NAME),
                ("{ a, b | c }", AFTER_NAME),
                ("{ a?: 1 }", OPTIONAL),
                ("{ a: any, \"b\"?: any }", OPTIONAL),
                ("{ a: any, b? }", OPTIONAL),
                ("{ readonly?: 1 }", OPTIONAL),
                ("{ true?: 1 }", OPTIONAL),
                ("{ a: any b: any }", "expected `,` or `;`"),
                ("{ a: any | }", TYPE),
                ("{ a: any,, }", PROPERTY),
                ("{ a: any; ; }", PROPERTY),
                ("{ a: any, 1: any }", PROPERTY),
                ("{ a: any, [b]: any }", PROPERTY),
                ("{ a: }", TYPE),
                ("{ a: , b: any }", TYPE),
                ("{ a: | \"x\" }", TYPE),
                ("{ a: \"x\" | }", TYPE),
                ("{ a: -\"b\" }", TYPE),
                ("{ a: 'b' }", TYPE),
                ("{ a: b\"c\" }", TYPE),
                ("{ a: - }", TYPE),
                ("{ a: - -1 }", TYPE),
                ("{ a: --1.5 }", TYPE),
                ("{ a: any, a: 1 }", TWICE),
                ("{ a: 1, b: 2; \"a\": 2 }", TWICE),
                ("Foo & { a, a }", TWICE),
                ("{ a: any | \"x\" }", ANY),
                ("{ a: \"x\" | unknown }", ANY),
                ("{ a: any | unknown }", ANY),
                ("{ a: r\"b\" }", STRING),
                ("{ a: r#\"b\"# }", STRING),
                ("{ r\"a\": any }", STRING),
                (
                    "{ a: 1u8 }",
                    "a number a property is equal to has no type suffix",
                ),
                (
                    "{ a: 1n }",
                    "a bigint is not a literal that `is_type_of` tests: a property is equal to \
                     a string, a number, `true`, `false` or `null`, and one that holds any \
                     bigint is `name: bigint`",
                ),
                ("{ a: 1e999 }", "expected a finite number"),
                (
                    "{ r#type: any }",
                    "`r#type` is written `type` in a test, as it is in TypeScript",
                ),
                (
                    "{ a: any, r#b: any }",
                    "`r#b` is written `b` in a test, as it is in TypeScript",
                ),
                (
                    "{ a: { b: any } }",
                    "an object type as the type of a property is not supported: \
                     a test goes one level deep, and `name: any` tests that the property is there",
                ),
                ("{ a: [any] }", TUPLE),
                ("{ a: (\"x\" | \"y\") }", PARENTHESES),
                (
                    "{ a: \"x\" & \"y\" }",
                    "an intersection is not supported in the type of a property",
                ),
                ("{ a: \"x\"[] }", ARRAY),
                (
                    "{ a: any, readonly b: any }",
                    "`readonly` is not supported: write the property alone",
                ),
                (
                    "{ a, readonly b }",
                    "`readonly` is not supported: write the property alone",
                ),
                (
                    "{ a, r#b }",
                    "`r#b` is written `b` in a test, as it is in TypeScript",
                ),
            ],
        );

        // A property may be named as a modifier of one is.
        assert_type_tests(
            &[
                ("{ readonly: any }", &[("readonly", "any")]),
                ("{ readonly }", &[("readonly", "any")]),
                ("{ a, readonly; }", &[("a", "any"), ("readonly", "any")]),
            ],
            &[],
        );
        // And as a literal is, first among the properties or not.
        assert_type_tests(
            &[
                (
                    "{ true: any, false: 1, null: null }",
                    &[("true", "any"), ("false", "1"), ("null", "null")],
                ),
                (
                    "{ false: true; true: false }",
                    &[("false", "true"), ("true", "false")],
                ),
                ("{ null: any }", &[("null", "any")]),
                (
                    "Foo & { true: \"a\" } | { type: any, in: 1 }",
                    &[("true", "\"a\""), ("type", "any"), ("in", "1")],
                ),
            ],
            &[],
        );
    }

    #[test]
    fn is_type_of_kinds() {
        const TYPE: &str = "expected the type of a property: a literal, `any`, `string`, \
                            `number`, `boolean`, `bigint`, `any[]` or a JS class";
        const ARRAY: &str = "what an array holds is not tested: an array is `any[]` or `unknown[]`";
        const READONLY: &str = "`readonly` is not supported: an array is `any[]` or `unknown[]`";
        const JS_PATH: &str =
            "a class is the Rust path of an imported type, `a::B`, and not its name in JS";

        let reserved = |word: &str| {
            format!(
                "`{word}` is not a type that `is_type_of` can test: an imported type \
                 of that name is written as a path, such as `self::{word}`"
            )
        };
        let [object, function, symbol, undefined, never, void] =
            ["object", "function", "symbol", "undefined", "never", "void"].map(reserved);

        assert_type_tests(
            &[
                (
                    "{ a: string, b: number, c: boolean, d: bigint, e: any[], f: unknown[] }",
                    &[
                        ("a", "string"),
                        ("b", "number"),
                        ("c", "boolean"),
                        ("d", "bigint"),
                        ("e", "any[]"),
                        ("f", "any[]"),
                    ],
                ),
                // A word for a type is that word alone, as it is written:
                // any other path is a class, and so is `Array`.
                (
                    "{ a: String, b: string::c, d: self::Array, e: Array, \"f-g\": Object, \
                     h: object::i, j: self::symbol, k: Function, l: any::m, n: readonly, \
                     o: ::undefined::p, q: readonly::r, s: string | readonly::t::u | readonly, \
                     v: self::string | super::any | crate::null }",
                    &[
                        ("a", "String"),
                        ("b", "string::c"),
                        ("d", "self::Array"),
                        ("e", "Array"),
                        ("f-g", "Object"),
                        ("h", "object::i"),
                        ("j", "self::symbol"),
                        ("k", "Function"),
                        ("l", "any::m"),
                        ("n", "readonly"),
                        ("o", "::undefined::p"),
                        ("q", "readonly::r"),
                        ("s", "string | readonly::t::u | readonly"),
                        ("v", "self::string | super::any | crate::null"),
                    ],
                ),
                // The type arguments of a class are of no test, and make a
                // class of a word.
                (
                    "{ a: js_sys::Array<JsString>, b: Map<K, V> | string, c: string<T>, \
                     d: a::B::<C>, e: any<T> | readonly<T>, f: r#type | r#mod::r#fn, \
                     g: class | default }",
                    &[
                        ("a", "js_sys::Array<JsString>"),
                        ("b", "Map<K,V> | string"),
                        ("c", "string<T>"),
                        ("d", "a::B::<C>"),
                        ("e", "any<T> | readonly<T>"),
                        ("f", "r#type | r#mod::r#fn"),
                        ("g", "class | default"),
                    ],
                ),
                (
                    "Msg & { a: string | any[]; b: \"x\" | number | null | temporal::Instant } \
                     | { c: Date | unknown[] | Date }",
                    &[
                        ("a", "string | any[]"),
                        ("b", "\"x\" | number | null | temporal::Instant"),
                        ("c", "Date | any[] | Date"),
                    ],
                ),
                // A name alone among properties with types.
                (
                    "{ body, content: any[], at: js_sys::Date; done }",
                    &[
                        ("body", "any"),
                        ("content", "any[]"),
                        ("at", "js_sys::Date"),
                        ("done", "any"),
                    ],
                ),
            ],
            &[
                ("{ a: object }", &object),
                ("{ a: function }", &function),
                ("{ a: symbol }", &symbol),
                ("{ a: undefined }", &undefined),
                ("{ a: never }", &never),
                ("{ a: void }", &void),
                ("{ a: string | object }", &object),
                // A class has no name in JS.
                ("{ a: b.C }", JS_PATH),
                ("{ a: string.c }", JS_PATH),
                ("{ a: globalThis.symbol }", JS_PATH),
                ("{ a: readonly.r }", JS_PATH),
                ("{ a: string | Temporal.Instant }", JS_PATH),
                ("{ a: b::C.d }", JS_PATH),
                ("{ a: b. }", JS_PATH),
                // A word that is no name of Rust starts no path.
                ("{ a: match }", TYPE),
                ("{ a: true::B }", TYPE),
                ("{ a: false.B }", TYPE),
                ("{ a: fn }", TYPE),
                ("{ a: b:: }", "unexpected end of input, expected identifier"),
                ("{ a: string b }", "expected `,` or `;`"),
                ("{ a: string = \"b\" }", "expected `,` or `;`"),
                ("{ a: string[] }", ARRAY),
                ("{ a: Foo[] }", ARRAY),
                ("{ a: a::Foo<T>[] }", ARRAY),
                ("{ a: any[][] }", ARRAY),
                ("{ a: string | number[] }", ARRAY),
                ("{ a: any[1] }", "expected `any[]`, an array"),
                ("{ a: unknown[any] }", "expected `unknown[]`, an array"),
                ("{ a: readonly string[] }", READONLY),
                ("{ a: readonly any[] }", READONLY),
                ("{ a: readonly Foo }", READONLY),
                ("{ a: readonly r::s }", READONLY),
                ("{ a: readonly[] }", READONLY),
                (
                    "{ a: string & Foo }",
                    "an intersection is not supported in the type of a property",
                ),
                (
                    "{ a: a::Foo & { b: 1 } }",
                    "an intersection is not supported in the type of a property",
                ),
                (
                    "{ a: any | string }",
                    "`any` and `unknown` are every value, so the rest of a union with one \
                     tests nothing: write `any` alone",
                ),
                (
                    "{ a: any[] | unknown }",
                    "`any` and `unknown` are every value, so the rest of a union with one \
                     tests nothing: write `any` alone",
                ),
            ],
        );
    }

    /// Return the namespace for each parsed import.
    fn import_namespaces(
        block_opts: proc_macro2::TokenStream,
        block: syn::ItemForeignMod,
    ) -> Result<Vec<Option<Vec<String>>>, super::Diagnostic> {
        use super::{ast, BindgenAttrs, MacroParse};

        let opts: BindgenAttrs = syn::parse2(block_opts).unwrap();
        let mut program = ast::Program::default();
        block.macro_parse(&mut program, opts)?;
        Ok(program
            .imports
            .into_iter()
            .map(|import| import.js_namespace)
            .collect())
    }

    fn ns(segments: &[&str]) -> Option<Vec<String>> {
        Some(segments.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn js_namespace_only_on_block() {
        let namespaces = import_namespaces(
            quote::quote! { js_namespace = ["a"] },
            syn::parse_quote! {
                extern "C" {
                    fn my_function();
                }
            },
        )
        .unwrap();
        assert_eq!(namespaces, vec![ns(&["a"])]);
    }

    #[test]
    fn js_namespace_only_on_item() {
        let namespaces = import_namespaces(
            quote::quote! {},
            syn::parse_quote! {
                extern "C" {
                    #[wasm_bindgen(js_namespace = ["b"])]
                    fn my_function();
                }
            },
        )
        .unwrap();
        assert_eq!(namespaces, vec![ns(&["b"])]);
    }

    #[test]
    fn js_namespace_absent_everywhere() {
        let namespaces = import_namespaces(
            quote::quote! {},
            syn::parse_quote! {
                extern "C" {
                    fn my_function();
                }
            },
        )
        .unwrap();
        assert_eq!(namespaces, vec![None]);
    }

    /// The variable that each function a block imports reads (`get`) or
    /// assigns (`set`), if it is an accessor of one, and the name of its shim.
    fn import_accessors(
        block_opts: proc_macro2::TokenStream,
        block: syn::ItemForeignMod,
    ) -> Vec<(Option<String>, String)> {
        use super::{ast, BindgenAttrs, MacroParse};

        let opts: BindgenAttrs = syn::parse2(block_opts).unwrap();
        let mut program = ast::Program::default();
        block.macro_parse(&mut program, opts).ok().unwrap();
        let functions = program.imports.into_iter().filter_map(|import| {
            let ast::ImportKind::Function(function) = import.kind else {
                return None;
            };
            let accessor = match function.kind {
                ast::ImportFunctionKind::Accessor(ast::Accessor::Getter(name)) => {
                    Some(format!("get {name}"))
                }
                ast::ImportFunctionKind::Accessor(ast::Accessor::Setter(name)) => {
                    Some(format!("set {name}"))
                }
                _ => None,
            };
            Some((accessor, function.shim.to_string()))
        });
        functions.collect()
    }

    #[test]
    fn free_accessor_names() {
        let accessors = import_accessors(
            quote::quote! {},
            syn::parse_quote! {
                extern "C" {
                    type Foo;
                    #[wasm_bindgen(getter)]
                    fn a() -> u32;
                    #[wasm_bindgen(getter = b)]
                    fn read_b() -> u32;
                    #[wasm_bindgen(getter, js_name = c)]
                    fn read_c() -> u32;
                    #[wasm_bindgen(setter)]
                    fn set_a(value: u32);
                    #[wasm_bindgen(setter = b)]
                    fn write_b(value: u32);
                    #[wasm_bindgen(setter, js_name = c)]
                    fn write_c(value: u32);
                    #[wasm_bindgen(setter, catch, js_namespace = ns)]
                    fn set_d(value: u32) -> Result<(), JsValue>;
                    fn call() -> u32;
                    #[wasm_bindgen(method, getter)]
                    fn property(this: &Foo) -> u32;
                    #[wasm_bindgen(static_method_of = Foo, getter)]
                    fn static_property() -> u32;
                }
            },
        );
        let accessors: Vec<_> = accessors.iter().map(|(a, _)| a.as_deref()).collect();
        assert_eq!(
            accessors,
            [
                Some("get a"),
                Some("get b"),
                Some("get c"),
                Some("set a"),
                Some("set b"),
                Some("set c"),
                Some("set d"),
                None,
                None,
                None,
            ]
        );
    }

    #[test]
    fn free_accessor_in_module() {
        let accessors = import_accessors(
            quote::quote! { module = "m" },
            syn::parse_quote! {
                extern "C" {
                    #[wasm_bindgen(getter)]
                    fn a() -> u32;
                    #[wasm_bindgen(setter, js_namespace = ns)]
                    fn set_b(value: u32);
                }
            },
        );
        let accessors: Vec<_> = accessors.iter().map(|(a, _)| a.as_deref()).collect();
        assert_eq!(accessors, [Some("get a"), Some("set b")]);
    }

    /// Whether a getter and a setter of `name` are accepted in a block.
    fn accessor_name_accepted(block_opts: proc_macro2::TokenStream, name: &str) -> (bool, bool) {
        use super::{ast, BindgenAttrs, MacroParse};

        let accepted = |block: syn::ItemForeignMod| {
            let opts: BindgenAttrs = syn::parse2(block_opts.clone()).unwrap();
            block
                .macro_parse(&mut ast::Program::default(), opts)
                .is_ok()
        };
        let getter = accepted(syn::parse_quote! {
            extern "C" {
                #[wasm_bindgen(getter, js_name = #name)]
                fn read() -> u32;
            }
        });
        let setter = accepted(syn::parse_quote! {
            extern "C" {
                #[wasm_bindgen(setter, js_name = #name)]
                fn write(value: u32);
            }
        });
        (getter, setter)
    }

    #[test]
    fn free_accessor_of_a_global_names_a_variable() {
        let global = |name| accessor_name_accepted(quote::quote! {}, name);
        for name in ["a", "$", "_a1", "undefined", "async", "of"] {
            assert_eq!(global(name), (true, true), "{name}");
        }
        for name in [
            "new",
            "this",
            "true",
            "false",
            "null",
            "super",
            "import",
            "class",
            "default",
            "let",
            "arguments",
            "await",
            "a-b",
            "1x",
            "",
            "a.b",
            "a b",
        ] {
            assert_eq!(global(name), (false, false), "{name}");
        }
        assert_eq!(global("eval"), (true, false));
    }

    #[test]
    fn free_accessor_of_a_member_names_a_property() {
        for name in [
            "new",
            "this",
            "default",
            "arguments",
            "eval",
            "a-b",
            "1x",
            "",
        ] {
            assert_eq!(
                accessor_name_accepted(quote::quote! { js_namespace = ns }, name),
                (true, true),
                "{name}"
            );
            // An export of a module is read and never assigned.
            assert_eq!(
                accessor_name_accepted(quote::quote! { module = "m" }, name),
                (true, false),
                "{name}"
            );
            assert_eq!(
                accessor_name_accepted(quote::quote! { module = "m", js_namespace = ns }, name),
                (true, true),
                "{name}"
            );
        }
    }

    #[test]
    fn free_accessor_has_a_shim_of_its_own() {
        let shims = |block| -> Vec<String> {
            let accessors = import_accessors(quote::quote! {}, block);
            accessors.into_iter().map(|(_, shim)| shim).collect()
        };
        let call = shims(syn::parse_quote! {
            extern "C" {
                fn a() -> u32;
            }
        });
        let getter = shims(syn::parse_quote! {
            extern "C" {
                #[wasm_bindgen(getter)]
                fn a() -> u32;
            }
        });
        let renamed = shims(syn::parse_quote! {
            extern "C" {
                #[wasm_bindgen(getter = b)]
                fn a() -> u32;
            }
        });
        assert_ne!(call, getter);
        assert_ne!(getter, renamed);
        assert_ne!(call, renamed);
    }

    /// Counts the warnings about conflicting options in an expansion.
    fn conflict_warnings(attr: proc_macro2::TokenStream, item: proc_macro2::TokenStream) -> usize {
        let tokens = crate::expand(attr, item).unwrap();
        tokens.to_string().matches("conflicts with").count()
    }

    #[test]
    fn conflicting_options_warn_once_with_js_name() {
        // `js_name` makes `function_from_decl` read the operation kind as well.
        let import = conflict_warnings(
            quote::quote! {},
            quote::quote! {
                extern "C" {
                    type Foo;
                    #[wasm_bindgen(method, getter, setter, js_name = renamed)]
                    fn set_renamed(this: &Foo, value: u32);
                }
            },
        );
        assert_eq!(import, 1);
        let export = conflict_warnings(
            quote::quote! { getter, setter, js_name = renamed },
            quote::quote! { pub fn set_renamed(value: u32) {} },
        );
        assert_eq!(export, 1);
    }

    #[test]
    fn accessor_on_constructor_warns() {
        let warnings = conflict_warnings(
            quote::quote! {},
            quote::quote! {
                extern "C" {
                    type Foo;
                    #[wasm_bindgen(constructor, getter)]
                    fn new() -> Foo;
                }
            },
        );
        assert_eq!(warnings, 1);
    }
}
