/*
 * Port of OpenJDK 25 HotSpot ClassListParser
 * (share/cds/classListParser.hpp / classListParser.cpp)
 */

/// Parsed entry from a HotSpot CDS `classlist` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassListEntry {
    Class {
        name: String,
        id: Option<i32>,
        super_id: Option<i32>,
        interfaces: Vec<i32>,
        source: Option<String>,
    },
    LambdaFormInvoker {
        line: String,
    },
    LambdaProxy {
        line: String,
    },
}

/// Port of HotSpot `ClassListParser`.
pub struct ClassListParser;

impl ClassListParser {
    pub fn parse(input: &str) -> Vec<ClassListEntry> {
        let mut out = Vec::new();
        for raw in input.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("@lambda-form-invoker") {
                out.push(ClassListEntry::LambdaFormInvoker {
                    line: rest.trim().to_string(),
                });
                continue;
            }
            if let Some(rest) = line.strip_prefix("@lambda-proxy") {
                out.push(ClassListEntry::LambdaProxy {
                    line: rest.trim().to_string(),
                });
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(name) = parts.next() else { continue };
            let mut id = None;
            let mut super_id = None;
            let mut interfaces = Vec::new();
            let mut source = None;
            let tokens: Vec<&str> = parts.collect();
            let mut i = 0;
            while i < tokens.len() {
                match tokens[i] {
                    "id:" if i + 1 < tokens.len() => {
                        id = tokens[i + 1].parse().ok();
                        i += 2;
                    }
                    "super:" if i + 1 < tokens.len() => {
                        super_id = tokens[i + 1].parse().ok();
                        i += 2;
                    }
                    "source:" if i + 1 < tokens.len() => {
                        source = Some(tokens[i + 1].to_string());
                        i += 2;
                    }
                    "interfaces:" => {
                        i += 1;
                        while i < tokens.len() && !tokens[i].ends_with(':') {
                            if let Ok(v) = tokens[i].parse() {
                                interfaces.push(v);
                            }
                            i += 1;
                        }
                    }
                    _ => i += 1,
                }
            }
            out.push(ClassListEntry::Class {
                name: name.to_string(),
                id,
                super_id,
                interfaces,
                source,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_list_parser_handles_classes_and_directives() {
        let txt = "\
# comment
java/lang/Object id: 0
java/lang/String id: 1 super: 0 interfaces: 2 3
@lambda-form-invoker [LF_RESOLVE] java.lang.invoke.DirectMethodHandle$Holder invokeStatic L_L
";
        let entries = ClassListParser::parse(txt);
        assert_eq!(entries.len(), 3);
        assert!(matches!(
            &entries[1],
            ClassListEntry::Class { name, id: Some(1), super_id: Some(0), interfaces, .. }
            if name == "java/lang/String" && interfaces == &[2, 3]
        ));
    }
}
