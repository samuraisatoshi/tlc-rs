//! Uma unidade de parse: ler e analisar o arquivo, e descobrir, dentro dele, quais módulos ele
//! estende e instancia e quais módulos internos ele tem.
//!
//! Derivado de `ParseUnit.java` e `SpecObj.java` (`findOrCreateParsedUnit`) do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::sync::Arc;

use tla_syntax::parser::parse;

use super::resolve::Resolved;
use super::{ModulePointer, MpId, ParseUnit, PuId, Source, Spec, Thrown};
use crate::location::Location;
use crate::syntax::Stn;

impl Spec {
    /// `findOrCreateParsedUnit(name, errors, firstCall)`.
    pub(crate) fn find_or_create_parsed_unit(
        &mut self,
        name: &str,
        first_call: bool,
    ) -> Result<PuId, Thrown> {
        let mut unit = self.unit_by_name(name);
        if unit.is_none() {
            let Some(found) = self.create_named_input_stream(name) else {
                let location = match self.next_extender_or_instancer {
                    None => String::new(),
                    Some(module) => format!(" imported in module {}", self.module_name_of(module)),
                };
                let text = format!("Cannot find source file for module {name}{location}.");
                self.parse_errors
                    .add_abort(&Location::null(), &text, true)?;
                unreachable!("addAbort com abort=true sempre devolve a exceção");
            };
            let Resolved {
                file_name,
                module_name,
                source,
                display_path,
            } = found;
            self.units.push(ParseUnit {
                name: module_name.clone(),
                file_name,
                source,
                display_path,
                tree: None,
                root_module: None,
                extendees: Vec::new(),
                extended_by: Vec::new(),
                instancees: Vec::new(),
                instanced_by: Vec::new(),
            });
            let id = PuId(self.units.len() - 1);
            self.unit_context.retain(|(known, _)| *known != module_name);
            self.unit_context.push((module_name, id));
            unit = Some(id);
        }
        let unit = unit.expect("unidade de parse criada");
        self.parse_file(unit, first_call)?;
        Ok(unit)
    }

    /// `ModulePointer.getName()`.
    pub(crate) fn module_name_of(&self, module: MpId) -> String {
        self.mods[module.0].tree.heirs()[0].heirs()[1].image()
    }

    /// `ParseUnit.parseFile(errors, firstCall)`.
    fn parse_file(&mut self, unit: PuId, first_call: bool) -> Result<(), Thrown> {
        if self.units[unit.0].tree.is_some() {
            return Ok(());
        }
        let (name, file_name, display, source) = {
            let u = &self.units[unit.0];
            (
                u.name.clone(),
                u.file_name.clone(),
                u.display_path.clone(),
                u.source.clone(),
            )
        };
        let text = match &source {
            Source::Standard(text) => (*text).to_string(),
            Source::Extracted(text) => text.to_string(),
            Source::File(path) => match std::fs::read(path) {
                Ok(bytes) => {
                    // O hash do trabalho do histórico de execuções (card 020) cobre o que foi lido.
                    tla_msg::reads::record(path, &bytes);
                    String::from_utf8_lossy(&bytes).into_owned()
                }
                Err(_) => {
                    let text =
                        format!("Error: source file '{file_name}' has apparently been deleted.");
                    self.parse_errors
                        .add_abort(&Location::null(), &text, true)?;
                    unreachable!("addAbort com abort=true sempre devolve a exceção");
                }
            },
        };
        self.println(&format!("Parsing file {display}"));
        let outcome = parse(&text);
        self.out.push_str(&outcome.stdout);
        if let Some(exception) = outcome.exception {
            return Err(Thrown::Java {
                class: exception.class,
                message: exception.message,
            });
        }
        let Some(tree) = outcome.tree else {
            let text = format!("Could not parse module {name} from file {file_name}");
            self.parse_errors
                .add_abort(&Location::module_location(&name), &text, true)?;
            unreachable!("addAbort com abort=true sempre devolve a exceção");
        };
        let tree = Arc::new(tree);
        let root = Stn::root(&tree);
        self.units[unit.0].tree = Some(Arc::clone(&tree));
        if first_call {
            self.root_module_name = Some(root.heirs()[0].heirs()[1].image());
        }
        let module = self.new_module_pointer(unit, root);
        self.units[unit.0].root_module = Some(module);
        self.determine_module_relationships(module, None);
        self.verify_file_and_module_names(unit)?;
        Ok(())
    }

    fn new_module_pointer(&mut self, unit: PuId, tree: Stn) -> MpId {
        self.mods.push(ModulePointer {
            parse_unit: unit,
            tree,
            outer: None,
            direct_inner: Vec::new(),
            extended_names: Vec::new(),
            instantiated_names: Vec::new(),
            context: Vec::new(),
        });
        MpId(self.mods.len() - 1)
    }

    /// `verifyEquivalenceOfFileAndModuleNames(errors)`.
    fn verify_file_and_module_names(&mut self, unit: PuId) -> Result<(), Thrown> {
        let u = &self.units[unit.0];
        let file_name = u.file_name.as_str();
        let after_separator = file_name.rsplit('/').next().unwrap_or(file_name);
        let stem = after_separator
            .rfind('.')
            .map_or(after_separator, |dot| &after_separator[..dot])
            .to_string();
        let tree = u.tree.as_ref().expect("árvore da unidade");
        let module_name = Stn::root(tree).heirs()[0].heirs()[1].image();
        if module_name != stem {
            let text = format!(
                "File name '{stem}' does not match the name '{module_name}' of the top level module it contains."
            );
            self.parse_errors
                .add_abort(&Location::null(), &text, true)?;
        }
        Ok(())
    }

    /// `determineModuleRelationships(currentModule, parent)`.
    fn determine_module_relationships(&mut self, current: MpId, parent: Option<MpId>) {
        self.mods[current.0].outer = parent;
        let tree = self.mods[current.0].tree.clone();
        let heirs = tree.heirs();
        let extends = heirs[1].heirs();
        let mut i = 1;
        while i < extends.len() {
            let name = extends[i].image();
            self.mods[current.0].extended_names.push(name);
            i += 2;
        }
        self.calculate_context_within_parse_unit(current);
        let body = heirs[2].heirs();
        for definition in &body {
            if definition.image() == "N_Module" {
                let unit = self.mods[current.0].parse_unit;
                let inner = self.new_module_pointer(unit, definition.clone());
                self.mods[current.0].direct_inner.push(inner);
                self.determine_module_relationships(inner, Some(current));
            } else {
                self.get_instances(definition, current);
            }
        }
    }

    /// `getInstances(treeNode, currentRelatives)`.
    fn get_instances(&mut self, node: &Stn, module: MpId) {
        let children = node.heirs();
        let mut first = 0;
        if node.image() == "N_NonLocalInstance" {
            let name = children[1].image();
            self.mods[module.0].instantiated_names.push(name);
            first = 2;
        }
        for child in &children[first.min(children.len())..] {
            self.get_instances(child, module);
        }
    }

    /// `ModuleContext.resolve(name)`.
    pub(crate) fn resolve_module_name(&self, module: MpId, name: &str) -> Option<MpId> {
        self.mods[module.0]
            .context
            .iter()
            .find(|(known, _)| known == name)
            .map(|&(_, target)| target)
    }

    /// `ModuleContext.bindIfNotBound(name, pointer)`.
    pub(crate) fn bind_if_not_bound(&mut self, module: MpId, name: &str, target: MpId) {
        if self.resolve_module_name(module, name).is_none() {
            self.mods[module.0].context.push((name.to_string(), target));
        }
    }

    /// `calculateContextWithinParseUnit(currentModule)`.
    fn calculate_context_within_parse_unit(&mut self, current: MpId) {
        if let Some(parent) = self.mods[current.0].outer {
            self.union_context(current, parent);
        }
        let mut ancestor = current;
        while let Some(parent) = self.mods[ancestor.0].outer {
            self.union_context(current, parent);
            let peers = self.mods[parent.0].direct_inner.clone();
            for &peer in &peers[..peers.len().saturating_sub(1)] {
                let name = self.module_name_of(peer);
                self.bind_if_not_bound(current, &name, peer);
            }
            ancestor = parent;
        }
        self.handle_extensions(current, Some(current));
    }

    /// `ModuleContext.union(unionee)`.
    fn union_context(&mut self, into: MpId, from: MpId) {
        let entries = self.mods[from.0].context.clone();
        for (name, target) in entries {
            self.bind_if_not_bound(into, &name, target);
        }
    }

    /// `handleExtensions(currentModule, otherModule)`.
    fn handle_extensions(&mut self, current: MpId, other: Option<MpId>) {
        let Some(other) = other else { return };
        let names = self.mods[other.0].extended_names.clone();
        for name in names {
            if let Some(resolved) = self.resolve_module_name(current, &name) {
                let inner = self.mods[resolved.0].direct_inner.clone();
                for upper in inner {
                    let upper_name = self.module_name_of(upper);
                    self.bind_if_not_bound(current, &upper_name, upper);
                    self.handle_extensions(current, Some(resolved));
                }
            }
        }
    }
}
