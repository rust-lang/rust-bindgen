use std::io::Write;

use crate::callbacks::IntKind;

use crate::ir::comp::CompKind;
use crate::ir::context::{BindgenContext, TypeId};
use crate::ir::function::{Function, FunctionKind};
use crate::ir::item::Item;
use crate::ir::item::ItemCanonicalName;
use crate::ir::item_kind::ItemKind;
use crate::ir::ty::{FloatKind, Type, TypeKind};
use crate::{args_are_cpp, file_is_cpp};

use super::{CodegenError, WrapAsVariadic};

pub(super) fn wrapper_is_cpp(ctx: &BindgenContext) -> bool {
    let options = ctx.options();
    args_are_cpp(&options.clang_args) ||
        options.input_headers.iter().any(|h| file_is_cpp(h))
}

fn get_loc(item: &Item) -> String {
    item.location()
        .map_or_else(|| "unknown".to_owned(), |x| x.to_string())
}

pub(super) trait CSerialize<'a> {
    type Extra;

    fn serialize<W: Write>(
        &self,
        ctx: &BindgenContext,
        extra: Self::Extra,
        stack: &mut Vec<String>,
        writer: &mut W,
    ) -> Result<(), CodegenError>;
}

impl<'a> CSerialize<'a> for Item {
    type Extra = &'a Option<WrapAsVariadic>;

    fn serialize<W: Write>(
        &self,
        ctx: &BindgenContext,
        extra: Self::Extra,
        stack: &mut Vec<String>,
        writer: &mut W,
    ) -> Result<(), CodegenError> {
        match self.kind() {
            ItemKind::Function(func) => {
                func.serialize(ctx, (self, extra), stack, writer)
            }
            kind => Err(CodegenError::Serialize {
                msg: format!("Cannot serialize item kind {kind:?}"),
                loc: get_loc(self),
            }),
        }
    }
}

impl<'a> CSerialize<'a> for Function {
    type Extra = (&'a Item, &'a Option<WrapAsVariadic>);

    fn serialize<W: Write>(
        &self,
        ctx: &BindgenContext,
        (item, wrap_as_variadic): Self::Extra,
        stack: &mut Vec<String>,
        writer: &mut W,
    ) -> Result<(), CodegenError> {
        if self.kind() != FunctionKind::Function {
            return Err(CodegenError::Serialize {
                msg: format!(
                    "Cannot serialize function kind {:?}",
                    self.kind(),
                ),
                loc: get_loc(item),
            });
        }

        let TypeKind::Function(signature) =
            ctx.resolve_type(self.signature()).kind()
        else {
            unreachable!()
        };

        assert!(!signature.is_variadic());

        let name = self.name();

        // Function arguments stored as `(name, type_id)` tuples.
        let args = {
            let mut count = 0;

            let idx_to_prune = wrap_as_variadic.as_ref().map(
                |WrapAsVariadic {
                     idx_of_va_list_arg, ..
                 }| *idx_of_va_list_arg,
            );

            signature
                .argument_types()
                .iter()
                .cloned()
                .enumerate()
                .filter_map(|(idx, (opt_name, type_id))| {
                    if Some(idx) == idx_to_prune {
                        None
                    } else {
                        Some((
                            opt_name.unwrap_or_else(|| {
                                let name = format!("arg_{count}");
                                count += 1;
                                name
                            }),
                            type_id,
                        ))
                    }
                })
                .collect::<Vec<_>>()
        };

        // The name used for the wrapper self.
        let wrap_name = format!("{name}{}", ctx.wrap_static_fns_suffix());

        let ret_item = ctx.resolve_item(signature.return_type());
        let ret_ty = ret_item.expect_type();

        let mut declarator = format!("{wrap_name}(").into_bytes();
        serialize_args(&args, ctx, &mut declarator)?;
        if wrap_as_variadic.is_some() {
            write!(declarator, ", ...")?;
        }
        write!(declarator, ")")?;
        stack.push(String::from_utf8(declarator).unwrap());
        ret_ty.serialize(ctx, ret_item, stack, writer)?;

        const INDENT: &str = "    ";

        if wrap_as_variadic.is_none() {
            if ret_ty.is_void() {
                write!(writer, " {{ {name}(")?;
            } else {
                write!(writer, " {{ return {name}(")?;
            }
        } else {
            writeln!(writer, " {{")?;

            if !ret_ty.is_void() {
                write!(writer, "{INDENT}")?;
                stack.push("ret".to_owned());
                ret_ty.serialize(ctx, ret_item, stack, writer)?;
                writeln!(writer, ";")?;
            }

            // Setup va_list
            writeln!(writer, "{INDENT}va_list ap;\n")?;
            writeln!(
                writer,
                "{INDENT}va_start(ap, {});",
                args.last().unwrap().0
            )?;

            write!(writer, "{INDENT}")?;
            // Write `ret = name(` or `name(` depending if the function returns something
            if !ret_ty.is_void() {
                write!(writer, "ret = ")?;
            }
            write!(writer, "{name}(")?;
        }

        // Get the arguments names and insert at the right place if necessary `ap`
        let mut args: Vec<_> = args.into_iter().map(|(name, _)| name).collect();
        if let Some(WrapAsVariadic {
            idx_of_va_list_arg, ..
        }) = wrap_as_variadic
        {
            args.insert(*idx_of_va_list_arg, "ap".to_owned());
        }

        // Write `arg_names);`.
        serialize_sep(", ", args.iter(), ctx, writer, |name, _, buf| {
            write!(buf, "{name}").map_err(From::from)
        })?;
        #[rustfmt::skip]
        write!(writer, ");{}", if wrap_as_variadic.is_none() { " " } else { "\n" })?;

        if wrap_as_variadic.is_some() {
            // End va_list and return the result if their is one
            writeln!(writer, "{INDENT}va_end(ap);")?;
            if !ret_ty.is_void() {
                writeln!(writer, "{INDENT}return ret;")?;
            }
        }

        writeln!(writer, "}}")?;

        Ok(())
    }
}

impl CSerialize<'_> for TypeId {
    type Extra = ();

    fn serialize<W: Write>(
        &self,
        ctx: &BindgenContext,
        (): Self::Extra,
        stack: &mut Vec<String>,
        writer: &mut W,
    ) -> Result<(), CodegenError> {
        let item = ctx.resolve_item(*self);
        item.expect_type().serialize(ctx, item, stack, writer)
    }
}

impl<'a> CSerialize<'a> for Type {
    type Extra = &'a Item;

    fn serialize<W: Write>(
        &self,
        ctx: &BindgenContext,
        item: Self::Extra,
        stack: &mut Vec<String>,
        writer: &mut W,
    ) -> Result<(), CodegenError> {
        // Type references can repeat the qualifier on the type they resolve to.
        let mut item = item;
        let mut ty = self;
        let mut is_const = ty.is_const();
        while let TypeKind::ResolvedTypeRef(type_id) = ty.kind() {
            item = ctx.resolve_item(*type_id);
            ty = item.expect_type();
            is_const |= ty.is_const();
        }

        match ty.kind() {
            TypeKind::Void => {
                if is_const {
                    write!(writer, "const ")?;
                }
                write!(writer, "void")?;
            }
            TypeKind::NullPtr => {
                if is_const {
                    write!(writer, "const ")?;
                }
                write!(writer, "nullptr_t")?;
            }
            TypeKind::Int(int_kind) => {
                if is_const {
                    write!(writer, "const ")?;
                }
                match int_kind {
                    IntKind::Bool => {
                        let name =
                            if wrapper_is_cpp(ctx) { "bool" } else { "_Bool" };
                        write!(writer, "{name}")?;
                    }
                    IntKind::SChar => write!(writer, "signed char")?,
                    IntKind::UChar => write!(writer, "unsigned char")?,
                    IntKind::WChar => write!(writer, "wchar_t")?,
                    IntKind::Short => write!(writer, "short")?,
                    IntKind::UShort => write!(writer, "unsigned short")?,
                    IntKind::Int => write!(writer, "int")?,
                    IntKind::UInt => write!(writer, "unsigned int")?,
                    IntKind::Long => write!(writer, "long")?,
                    IntKind::ULong => write!(writer, "unsigned long")?,
                    IntKind::LongLong => write!(writer, "long long")?,
                    IntKind::ULongLong => write!(writer, "unsigned long long")?,
                    IntKind::Char { .. } => write!(writer, "char")?,
                    int_kind => {
                        return Err(CodegenError::Serialize {
                            msg: format!(
                                "Cannot serialize integer kind {int_kind:?}"
                            ),
                            loc: get_loc(item),
                        })
                    }
                }
            }
            TypeKind::Float(float_kind) => {
                if is_const {
                    write!(writer, "const ")?;
                }
                match float_kind {
                    FloatKind::Float16 => write!(writer, "_Float16")?,
                    FloatKind::Float => write!(writer, "float")?,
                    FloatKind::Double => write!(writer, "double")?,
                    FloatKind::LongDouble => write!(writer, "long double")?,
                    FloatKind::Float128 => write!(writer, "__float128")?,
                }
            }
            TypeKind::Complex(float_kind) => {
                if is_const {
                    write!(writer, "const ")?;
                }
                match float_kind {
                    FloatKind::Float16 => write!(writer, "_Float16 _Complex")?,
                    FloatKind::Float => write!(writer, "float _Complex")?,
                    FloatKind::Double => write!(writer, "double _Complex")?,
                    FloatKind::LongDouble => {
                        write!(writer, "long double _Complex")?;
                    }
                    FloatKind::Float128 => write!(writer, "__complex128")?,
                }
            }
            TypeKind::Alias(type_id) => {
                if let Some(name) = ty.name() {
                    if is_const {
                        write!(writer, "const {name}")?;
                    } else {
                        write!(writer, "{name}")?;
                    }
                } else {
                    type_id.serialize(ctx, (), stack, writer)?;
                }
            }
            TypeKind::Array(type_id, length) => {
                // A pointer must bind before the array suffix.
                let needs_parens =
                    stack.last().is_some_and(|part| part.starts_with('*'));
                let declarator: String = stack.drain(..).rev().collect();
                let declarator = if needs_parens {
                    format!("({declarator}) [{length}]")
                } else if declarator.is_empty() {
                    format!("[{length}]")
                } else {
                    format!("{declarator} [{length}]")
                };
                stack.push(declarator);
                type_id.serialize(ctx, (), stack, writer)?;
            }
            TypeKind::Function(signature) => {
                if is_const {
                    stack.push("const ".to_string());
                }

                let mut declarator = Vec::new();
                write!(declarator, "(")?;
                while let Some(part) = stack.pop() {
                    write!(declarator, "{part}")?;
                }
                write!(declarator, ") (")?;

                let args = signature.argument_types();
                if args.is_empty() {
                    write!(declarator, "void")?;
                } else {
                    serialize_sep(
                        ", ",
                        args.iter(),
                        ctx,
                        &mut declarator,
                        |(name, type_id), ctx, buf| {
                            let mut stack: Vec<_> =
                                name.iter().cloned().collect();
                            type_id.serialize(ctx, (), &mut stack, buf)
                        },
                    )?;
                }
                write!(declarator, ")")?;
                stack.push(String::from_utf8(declarator).unwrap());
                signature.return_type().serialize(ctx, (), stack, writer)?;
            }
            TypeKind::Pointer(type_id) => {
                if is_const {
                    stack.push("*const ".to_owned());
                } else {
                    stack.push("*".to_owned());
                }
                type_id.serialize(ctx, (), stack, writer)?;
            }
            TypeKind::Comp(comp_info) => {
                if is_const {
                    write!(writer, "const ")?;
                }

                let name = item.canonical_name(ctx);

                match comp_info.kind() {
                    CompKind::Struct => write!(writer, "struct {name}")?,
                    CompKind::Union => write!(writer, "union {name}")?,
                }
            }
            TypeKind::Enum(_enum_ty) => {
                if is_const {
                    write!(writer, "const ")?;
                }

                let name = item.canonical_name(ctx);
                write!(writer, "enum {name}")?;
            }
            ty => {
                return Err(CodegenError::Serialize {
                    msg: format!("Cannot serialize type kind {ty:?}"),
                    loc: get_loc(item),
                })
            }
        }

        if !stack.is_empty() {
            write!(writer, " ")?;
            while let Some(item) = stack.pop() {
                write!(writer, "{item}")?;
            }
        }

        Ok(())
    }
}

fn serialize_args<W: Write>(
    args: &[(String, TypeId)],
    ctx: &BindgenContext,
    writer: &mut W,
) -> Result<(), CodegenError> {
    if args.is_empty() {
        write!(writer, "void")?;
    } else {
        serialize_sep(
            ", ",
            args.iter(),
            ctx,
            writer,
            |(name, type_id), ctx, buf| {
                type_id.serialize(ctx, (), &mut vec![name.clone()], buf)
            },
        )?;
    }

    Ok(())
}

fn serialize_sep<
    W: Write,
    F: FnMut(I::Item, &BindgenContext, &mut W) -> Result<(), CodegenError>,
    I: Iterator,
>(
    sep: &str,
    mut iter: I,
    ctx: &BindgenContext,
    buf: &mut W,
    mut f: F,
) -> Result<(), CodegenError> {
    if let Some(item) = iter.next() {
        f(item, ctx, buf)?;
        let sep = sep.as_bytes();
        for item in iter {
            buf.write_all(sep)?;
            f(item, ctx, buf)?;
        }
    }

    Ok(())
}
