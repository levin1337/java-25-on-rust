/*
 * ObjectMethods.bootstrap support for records.
 *
 * JDK records generate toString/hashCode/equals as invokedynamic call sites
 * bootstrapped by java.lang.runtime.ObjectMethods. Instead of the full
 * MethodHandle machinery, we evaluate the three Object methods directly:
 * the bootstrap arguments carry the record Class, the ";"-separated field
 * names and getField MethodHandles (the names alone suffice for us).
 */

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::classfile::classFileParser::Constant;
use crate::share::interpreter::bootstrapInfo::{BootstrapArg, BootstrapInfo};
use crate::share::interpreter::bytecodeInterpreter::{self, Value};
use crate::share::interpreter::linkResolver::LinkResolver;
use crate::share::oops::instanceKlass::InstanceKlass;
use std::io::{self, Error, Write};
use std::sync::Arc;

fn is_object_methods_bootstrap(
    klass: &InstanceKlass<'_>,
    bs_info: &BootstrapInfo,
) -> io::Result<bool> {
    let Constant::MethodHandle(_, ref_index) = klass.constant(bs_info.bsm_ref())? else {
        return Ok(false);
    };
    let [owner, name, _desc] = klass.memberRef(*ref_index, false)?;
    Ok(owner == b"java/lang/runtime/ObjectMethods" && name == b"bootstrap")
}

/// How to read a single record component from a record instance.
enum ComponentGetter {
    Field {
        display_name: String,
        slot: usize,
    },
    Method {
        display_name: String,
        name: Vec<u8>,
        descriptor: Vec<u8>,
    },
}

/// Field (name -> slot, descriptor) lookup on the record class.
fn record_field<'a>(
    record: &InstanceKlass<'a>,
    name: &[u8],
) -> io::Result<(usize, Vec<u8>)> {
    let descriptor = record
        .class
        .fields
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.descriptor.to_vec())
        .ok_or_else(|| {
            Error::other(format!(
                "Record component field not found: {}.{}",
                String::from_utf8_lossy(record.class.name),
                String::from_utf8_lossy(name)
            ))
        })?;
    let slot = record.instanceField(name, &descriptor)?;
    Ok((slot, descriptor))
}

/// Resolves record components from `ObjectMethods.bootstrap` arguments:
/// `args[1]` is the ";"-separated display names for `toString()`, and
/// `args[2..]` are the actual getter `MethodHandle`s (`REF_getField` or
/// accessor methods, whose names may be obfuscated/remapped differently from
/// `args[1]`, or `args[1]` may be empty for `equals`/`hashCode`).
fn resolve_components<'a>(
    klass: &InstanceKlass<'a>,
    record: &InstanceKlass<'a>,
    args: &[BootstrapArg],
) -> io::Result<Vec<ComponentGetter>> {
    let display_names: Vec<String> = match args.get(1) {
        Some(BootstrapArg::String(names)) => names
            .split(';')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    };

    let getter_args = if args.len() > 2 { &args[2..] } else { &[] };
    if !getter_args.is_empty() {
        let mut components = Vec::with_capacity(getter_args.len());
        for (i, arg) in getter_args.iter().enumerate() {
            match arg {
                BootstrapArg::MethodHandle { kind, index } => match *kind {
                    // REF_getField (1)
                    1 => {
                        let [_owner, field_name, desc] = klass.memberRef(*index, true)?;
                        let slot = record
                            .instanceField(field_name, desc)
                            .or_else(|_| record_field(record, field_name).map(|(s, _)| s))?;
                        let display_name = display_names
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| String::from_utf8_lossy(field_name).into_owned());
                        components.push(ComponentGetter::Field { display_name, slot });
                    }
                    // REF_invokeVirtual (5), REF_invokeSpecial (7), REF_invokeInterface (9)
                    5 | 7 | 9 => {
                        let [_owner, method_name, desc] = klass.memberRef(*index, false)?;
                        let display_name = display_names
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| String::from_utf8_lossy(method_name).into_owned());
                        components.push(ComponentGetter::Method {
                            display_name,
                            name: method_name.to_vec(),
                            descriptor: desc.to_vec(),
                        });
                    }
                    _ => {
                        if let Some(name) = display_names.get(i) {
                            let (slot, _) = record_field(record, name.as_bytes())?;
                            components.push(ComponentGetter::Field {
                                display_name: name.clone(),
                                slot,
                            });
                        }
                    }
                },
                _ => {
                    if let Some(name) = display_names.get(i) {
                        let (slot, _) = record_field(record, name.as_bytes())?;
                        components.push(ComponentGetter::Field {
                            display_name: name.clone(),
                            slot,
                        });
                    }
                }
            }
        }
        return Ok(components);
    }

    // Fallback when no getter MethodHandles are present in bootstrap args.
    let mut components = Vec::with_capacity(display_names.len());
    for name in display_names {
        let (slot, _) = record_field(record, name.as_bytes())?;
        components.push(ComponentGetter::Field {
            display_name: name,
            slot,
        });
    }
    Ok(components)
}

fn component_value<'a>(
    loader: &ClassLoader<'a>,
    receiver: Value<'a>,
    object: &crate::share::oops::instanceOop::InstanceOop<'a>,
    record: &Arc<InstanceKlass<'a>>,
    getter: &ComponentGetter,
    output: &mut dyn Write,
    depth: usize,
) -> io::Result<Value<'a>> {
    match getter {
        ComponentGetter::Field { slot, .. } => {
            Ok(object.fields.get(*slot).copied().unwrap_or(Value::Null))
        }
        ComponentGetter::Method {
            name, descriptor, ..
        } => {
            let (target, code) = LinkResolver::resolve_virtual_call(record, name, descriptor)?;
            let flags = target
                .class
                .methods
                .iter()
                .find(|m| m.name == name.as_slice() && m.descriptor == descriptor.as_slice())
                .map(|m| m.accessFlags)
                .unwrap_or(0);
            Ok(bytecodeInterpreter::execute(
                loader,
                &target,
                code,
                &[receiver],
                output,
                depth + 1,
                flags,
            )?
            .unwrap_or(Value::Null))
        }
    }
}

fn string_text<'a>(
    loader: &ClassLoader<'a>,
    value: Value<'a>,
) -> Option<std::borrow::Cow<'a, str>> {
    crate::share::prims::stringNatives::string(loader, value)
        .ok()
        .flatten()
}

fn string_hash(text: &str) -> i32 {
    text.encode_utf16()
        .fold(0i32, |hash, unit| {
            hash.wrapping_mul(31).wrapping_add(i32::from(unit))
        })
}

fn field_hash<'a>(
    loader: &ClassLoader<'a>,
    value: Value<'a>,
    output: &mut dyn Write,
    depth: usize,
) -> io::Result<i32> {
    match value {
        Value::Int(v) => Ok(v),
        Value::Long(v) => Ok((((v as u64) ^ ((v as u64) >> 32)) as u32) as i32),
        Value::Float(v) => Ok(v.to_bits() as i32),
        Value::Double(v) => {
            let bits = v.to_bits();
            Ok(((bits ^ (bits >> 32)) as u32) as i32)
        }
        Value::Null => Ok(0),
        Value::Object(handle) => {
            if let Some(text) = string_text(loader, value) {
                return Ok(string_hash(&text));
            }
            let klass = {
                let objects = loader.borrow_objects();
                objects.get(handle).map(|o| Arc::clone(&o.klass))
            };
            if let Some(klass) = klass {
                if let Ok((target, code)) =
                    LinkResolver::resolve_virtual_call(&klass, b"hashCode", b"()I")
                {
                    if target.class.name != b"java/lang/Object" {
                        let flags = target
                            .class
                            .methods
                            .iter()
                            .find(|m| m.name == b"hashCode" && m.descriptor == b"()I")
                            .map(|m| m.accessFlags)
                            .unwrap_or(0);
                        if let Some(Value::Int(h)) = bytecodeInterpreter::execute(
                            loader,
                            &target,
                            code,
                            &[value],
                            output,
                            depth + 1,
                            flags,
                        )? {
                            return Ok(h);
                        }
                    }
                }
            }
            Ok(crate::share::prims::objectNatives::identity(loader, value))
        }
        _ => match string_text(loader, value) {
            Some(text) => Ok(string_hash(&text)),
            None => Ok(crate::share::prims::objectNatives::identity(loader, value)),
        },
    }
}

fn values_equal<'a>(
    loader: &ClassLoader<'a>,
    a: Value<'a>,
    b: Value<'a>,
    output: &mut dyn Write,
    depth: usize,
) -> io::Result<bool> {
    use crate::share::interpreter::bytecodeInterpreter::Value as V;
    match (a, b) {
        (V::Null, V::Null) => Ok(true),
        (V::Null, _) | (_, V::Null) => Ok(false),
        (V::Int(x), V::Int(y)) => Ok(x == y),
        (V::Long(x), V::Long(y)) => Ok(x == y),
        (V::Float(x), V::Float(y)) => Ok(x.to_bits() == y.to_bits()),
        (V::Double(x), V::Double(y)) => Ok(x.to_bits() == y.to_bits()),
        _ => {
            if let (Some(sa), Some(sb)) = (string_text(loader, a), string_text(loader, b)) {
                return Ok(sa == sb);
            }
            match (a, b) {
                (V::Object(x), V::Object(y)) if x == y => Ok(true),
                (V::Object(x), _) => {
                    let klass = {
                        let objects = loader.borrow_objects();
                        objects.get(x).map(|o| Arc::clone(&o.klass))
                    };
                    if let Some(klass) = klass {
                        if let Ok((target, code)) = LinkResolver::resolve_virtual_call(
                            &klass,
                            b"equals",
                            b"(Ljava/lang/Object;)Z",
                        ) {
                            if target.class.name != b"java/lang/Object" {
                                let flags = target
                                    .class
                                    .methods
                                    .iter()
                                    .find(|m| {
                                        m.name == b"equals"
                                            && m.descriptor == b"(Ljava/lang/Object;)Z"
                                    })
                                    .map(|m| m.accessFlags)
                                    .unwrap_or(0);
                                if let Some(Value::Int(eq)) = bytecodeInterpreter::execute(
                                    loader,
                                    &target,
                                    code,
                                    &[a, b],
                                    output,
                                    depth + 1,
                                    flags,
                                )? {
                                    return Ok(eq != 0);
                                }
                            }
                        }
                    }
                    Ok(false)
                }
                (V::ObjectArray(x), V::ObjectArray(y))
                | (V::PrimitiveArray(x), V::PrimitiveArray(y)) => Ok(x == y),
                (V::String(x), V::String(y)) => Ok(x == y),
                _ => Ok(false),
            }
        }
    }
}

/// Attempts to service an invokedynamic call site through
/// ObjectMethods.bootstrap (record toString/hashCode/equals).
/// Returns `Ok(None)` for other bootstraps.
pub fn invoke<'a>(
    loader: &ClassLoader<'a>,
    klass: &InstanceKlass<'a>,
    bs_info: &BootstrapInfo,
    captured: &[Value<'a>],
    output: &mut dyn Write,
    depth: usize,
) -> io::Result<Option<Value<'a>>> {
    if !is_object_methods_bootstrap(klass, bs_info)? {
        return Ok(None);
    }
    let args = bs_info.arguments();
    let Some(BootstrapArg::Klass(record_name)) = args.first() else {
        return Err(Error::other("ObjectMethods: missing record class"));
    };

    let record = loader.load(record_name.as_bytes())?;
    let components = resolve_components(klass, &record, args)?;
    let receiver = captured.first().copied().unwrap_or(Value::Null);
    let method = bs_info.name().as_bytes();

    let object = match receiver {
        Value::Object(handle) => {
            let objects = loader.borrow_objects();
            objects
                .get(handle)
                .map(|o| crate::share::oops::instanceOop::InstanceOop {
                    klass: Arc::clone(&o.klass),
                    fields: o.fields.clone(),
                })
        }
        _ => None,
    };

    match method {
        b"toString" => {
            let Some(object) = object else {
                return Ok(Some(Value::HostString("null".into())));
            };
            // Simple name: last '/' segment, then last '$' segment.
            let dotted = record_name.replace('/', ".");
            let simple = dotted
                .rsplit('.')
                .next()
                .unwrap_or(&dotted)
                .rsplit('$')
                .next()
                .unwrap_or(dotted.as_str());
            let mut text = format!("{simple}[");
            for (i, comp) in components.iter().enumerate() {
                if i > 0 {
                    text.push_str(", ");
                }
                let label = match comp {
                    ComponentGetter::Field { display_name, .. }
                    | ComponentGetter::Method { display_name, .. } => display_name.as_str(),
                };
                let value =
                    component_value(loader, receiver, &object, &record, comp, output, depth)?;
                text.push_str(&format!("{label}="));
                text.push_str(&bytecodeInterpreter::describeValue(
                    loader,
                    value,
                    output,
                    depth + 1,
                )?);
            }
            text.push(']');
            Ok(Some(Value::HostString(loader.storage.alloc_str(&text))))
        }
        b"hashCode" => {
            let Some(object) = object else {
                return Ok(Some(Value::Int(0)));
            };
            let mut hash = 1i32;
            for comp in &components {
                let value =
                    component_value(loader, receiver, &object, &record, comp, output, depth)?;
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(field_hash(loader, value, output, depth)?);
            }
            Ok(Some(Value::Int(hash)))
        }
        b"equals" => {
            let other = captured.get(1).copied().unwrap_or(Value::Null);
            let result = match (object, other) {
                (Some(object), Value::Object(handle)) => {
                    let (other_fields, same_klass) = {
                        let objects = loader.borrow_objects();
                        match objects.get(handle) {
                            Some(other_obj) => (
                                other_obj.fields.clone(),
                                Arc::ptr_eq(&other_obj.klass, &record),
                            ),
                            None => return Ok(Some(Value::Int(0))),
                        }
                    };
                    if !same_klass {
                        return Ok(Some(Value::Int(0)));
                    }
                    let other_object = crate::share::oops::instanceOop::InstanceOop {
                        klass: Arc::clone(&record),
                        fields: other_fields,
                    };
                    let mut equal = true;
                    for comp in &components {
                        let a = component_value(
                            loader, receiver, &object, &record, comp, output, depth,
                        )?;
                        let b = component_value(
                            loader,
                            other,
                            &other_object,
                            &record,
                            comp,
                            output,
                            depth,
                        )?;
                        if !values_equal(loader, a, b, output, depth)? {
                            equal = false;
                            break;
                        }
                    }
                    equal
                }
                _ => false,
            };
            Ok(Some(Value::Int(i32::from(result))))
        }
        _ => Ok(None),
    }
}
