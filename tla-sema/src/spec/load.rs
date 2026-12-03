//! A carga de uma especificação: do arquivo raiz aos módulos que ele estende e instancia, um de
//! cada vez, na ordem em que o SANY os descobre, resolvendo os nomes de módulo entre eles e
//! calculando a ordem das análises semânticas.
//!
//! Derivado de `SpecObj.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use super::{MpId, PuId, Spec, Thrown};
use crate::location::Location;

impl Spec {
    /// `loadSpec(rootExternalModuleName, errors)`.
    pub(crate) fn load_spec(&mut self, root_name: &str) -> Result<(), Thrown> {
        let root_unit = self.find_or_create_parsed_unit(root_name, true)?;
        self.root_unit = Some(root_unit);
        let root_module = self.units[root_unit.0]
            .root_module
            .expect("módulo raiz da unidade");
        self.root_mod = Some(root_module);
        if self.validate_parse_units {
            self.validate_parse_unit(root_unit);
        }

        while self.find_next_unresolved_extension(root_module)
            || self.find_next_unresolved_instantiation(root_module)
        {
            let name = self.next_parse_unit_name.clone();
            let next = match self.unit_by_name(&name) {
                None => self.find_or_create_parsed_unit(&name, false)?,
                Some(known) => known,
            };
            let from = self
                .next_extender_or_instancer
                .expect("NullPointerException: nextExtenderOrInstancerModule");
            let extender = self.mods[from.0].parse_unit;
            if self.extension_found {
                if self.validate_parse_units {
                    self.validate_parse_unit(next);
                }
                self.units[extender.0].extendees.push(next);
                self.units[next.0].extended_by.push(extender);
            }
            if self.instantiation_found {
                self.units[extender.0].instancees.push(next);
                self.units[next.0].instanced_by.push(extender);
            }
            self.non_circularity_test(next)?;
            if self.extension_found {
                self.resolve_names_between_spec_and_extension(from, next);
            }
            if self.instantiation_found {
                self.resolve_names_between_spec_and_instantiation(from, next);
            }
        }
        self.calculate_dependencies(root_unit);
        Ok(())
    }

    /// `validateParseUnit(parseUnit)`: confere a tradução PlusCal da unidade. O primeiro passo,
    /// `parseUnit.getParseTree().getLocation()`, usa a classe `Location` e, com isso, interna
    /// `--unknown--` (decisão D20); é também o recorte que o `pcal.Validator` lê (só as linhas do
    /// módulo, nunca o que vem antes dele). O que ele escreve sai na saída do SANY, onde o jar escreve.
    fn validate_parse_unit(&mut self, unit: PuId) {
        crate::location::touch_class();
        let path = match &self.units[unit.0].source {
            super::Source::File(path) => path.clone(),
            _ => return,
        };
        let Some(root_module) = self.units[unit.0].root_module else {
            return;
        };
        let location = self.mods[root_module.0].tree.location();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let name = self.units[unit.0].name.clone();
        for line in tla_pcal::validator::messages(module_lines(&text, &location), &name) {
            self.println(&line);
        }
        if has_pluscal_algorithm(&text) {
            self.pluscal_units.push(name);
        }
    }

    /// `calculateDependencies(currentParseUnit)`.
    fn calculate_dependencies(&mut self, current: PuId) {
        for extendee in self.units[current.0].extendees.clone() {
            self.calculate_dependencies(extendee);
        }
        for instancee in self.units[current.0].instancees.clone() {
            self.calculate_dependencies(instancee);
        }
        let name = self.units[current.0].name.clone();
        if !self.semantic_analysis_vector.contains(&name) {
            self.semantic_analysis_vector.push(name);
        }
    }

    /// `nonCircularityTest(parseUnit, errors)`.
    fn non_circularity_test(&mut self, unit: PuId) -> Result<(), Thrown> {
        let mut visited: Vec<PuId> = Vec::new();
        let mut path = vec![unit];
        self.non_circularity_body(unit, unit, &mut visited, &mut path)
    }

    fn non_circularity_body(
        &mut self,
        unit: PuId,
        candidate: PuId,
        visited: &mut Vec<PuId>,
        path: &mut Vec<PuId>,
    ) -> Result<(), Thrown> {
        if visited.contains(&candidate) {
            return Ok(());
        }
        visited.push(candidate);
        // `referencees.appendNoRepeats(...)` altera a própria lista de extendees da unidade.
        let instancees = self.units[candidate.0].instancees.clone();
        for instancee in instancees {
            if !self.units[candidate.0].extendees.contains(&instancee) {
                self.units[candidate.0].extendees.push(instancee);
            }
        }
        let referencees = self.units[candidate.0].extendees.clone();
        for referencee in referencees {
            if referencee == unit {
                let text = format!(
                    "Circular dependency among .tla files; dependency cycle is:\n\n  {}",
                    self.path_to_string(path)
                );
                self.parse_errors
                    .add_abort(&Location::null(), &text, true)?;
            } else {
                path.push(referencee);
                self.non_circularity_body(unit, referencee, visited, path)?;
                path.pop();
            }
        }
        Ok(())
    }

    fn path_to_string(&self, path: &[PuId]) -> String {
        let mut text = String::new();
        for &unit in path {
            text.push_str(&self.units[unit.0].file_name);
            text.push_str(" --> ");
        }
        text.push_str(&self.units[path[0].0].file_name);
        text
    }

    /// `findNextUnresolvedExtention(currentModule)`.
    fn find_next_unresolved_extension(&mut self, current: MpId) -> bool {
        let mut visited = Vec::new();
        self.find_next_unresolved_extension_body(current, &mut visited)
    }

    fn find_next_unresolved_extension_body(
        &mut self,
        current: MpId,
        visited: &mut Vec<MpId>,
    ) -> bool {
        if visited.contains(&current) {
            self.extension_found = false;
            return false;
        }
        visited.push(current);
        let extendees = self.mods[current.0].extended_names.clone();
        let instancees = self.mods[current.0].instantiated_names.clone();
        for name in &extendees {
            if self.resolve_module_name(current, name).is_none() {
                self.next_parse_unit_name = name.clone();
                self.next_extender_or_instancer = Some(current);
                self.extension_found = true;
                return true;
            }
        }
        for name in &extendees {
            let target = self
                .resolve_module_name(current, name)
                .expect("NullPointerException: extendee não resolvido");
            if self.find_next_unresolved_extension_body(target, visited) {
                self.extension_found = true;
                return true;
            }
        }
        for name in &instancees {
            if let Some(target) = self.resolve_module_name(current, name) {
                if self.find_next_unresolved_extension_body(target, visited) {
                    self.extension_found = true;
                    return true;
                }
            }
        }
        for inner in self.mods[current.0].direct_inner.clone() {
            if self.find_next_unresolved_extension_body(inner, visited) {
                self.extension_found = true;
                return true;
            }
        }
        self.extension_found = false;
        false
    }

    /// `findNextUnresolvedInstantiation(currentModule)`.
    fn find_next_unresolved_instantiation(&mut self, current: MpId) -> bool {
        let mut visited = Vec::new();
        self.find_next_unresolved_instantiation_body(current, &mut visited)
    }

    fn find_next_unresolved_instantiation_body(
        &mut self,
        current: MpId,
        visited: &mut Vec<MpId>,
    ) -> bool {
        if visited.contains(&current) {
            self.instantiation_found = false;
            return false;
        }
        visited.push(current);
        let extendees = self.mods[current.0].extended_names.clone();
        let instancees = self.mods[current.0].instantiated_names.clone();
        for name in &instancees {
            if self.resolve_module_name(current, name).is_none()
                && !self.instance_resolves_to_internal_module(current, name)
            {
                self.next_parse_unit_name = name.clone();
                self.next_extender_or_instancer = Some(current);
                self.instantiation_found = true;
                return true;
            }
        }
        for name in &extendees {
            let target = self
                .resolve_module_name(current, name)
                .expect("NullPointerException: extendee não resolvido");
            if self.find_next_unresolved_instantiation_body(target, visited) {
                self.instantiation_found = true;
                return true;
            }
        }
        for name in &instancees {
            if let Some(target) = self.resolve_module_name(current, name) {
                if self.find_next_unresolved_instantiation_body(target, visited) {
                    self.instantiation_found = true;
                    return true;
                }
            }
        }
        for inner in self.mods[current.0].direct_inner.clone() {
            if self.find_next_unresolved_instantiation_body(inner, visited) {
                self.instantiation_found = true;
                return true;
            }
        }
        self.instantiation_found = false;
        false
    }

    /// `instanceResolvesToInternalModule(currentModule, instanceeName)`.
    fn instance_resolves_to_internal_module(&self, current: MpId, instancee: &str) -> bool {
        let body = self.mods[current.0].tree.heirs()[2].heirs();
        let mut internal_modules_seen: Vec<String> = Vec::new();
        for definition in &body {
            match definition.image().as_str() {
                "N_Module" => {
                    internal_modules_seen.push(definition.heirs()[0].heirs()[1].image());
                }
                "N_Instance" => {
                    let heirs = definition.heirs();
                    let index = usize::from(heirs[0].image() == "LOCAL");
                    let name = heirs[index].heirs()[1].image();
                    if name == instancee {
                        return internal_modules_seen.iter().any(|seen| seen == instancee);
                    }
                }
                "N_ModuleDefinition" => {
                    let heirs = definition.heirs();
                    let index = if heirs[0].image() == "LOCAL" { 3 } else { 2 };
                    let name = heirs[index].heirs()[1].image();
                    if name == instancee {
                        return internal_modules_seen.iter().any(|seen| seen == instancee);
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// `directlyExtends(mod1, mod2)`.
    fn directly_extends(&self, first: MpId, second: MpId) -> bool {
        self.mods[first.0]
            .extended_names
            .iter()
            .any(|name| self.resolve_module_name(first, name) == Some(second))
    }

    /// `getModulesIndirectlyExtending(module)`.
    fn modules_indirectly_extending(&self, module: MpId) -> Vec<MpId> {
        let mut extenders = vec![module];
        let mut additions = true;
        let mut last_start = 0;
        let mut last_end = extenders.len();
        while additions {
            additions = false;
            let mut i = last_start;
            while i < last_end {
                for candidate in 0..self.mods.len() {
                    let candidate = MpId(candidate);
                    if self.directly_extends(candidate, extenders[i]) {
                        extenders.push(candidate);
                        additions = true;
                    }
                }
                last_start = last_end;
                last_end = extenders.len();
                i += 1;
            }
        }
        extenders
    }

    /// `resolveNamesBetweenSpecAndInstantiation(instancer, instancee)`.
    fn resolve_names_between_spec_and_instantiation(&mut self, instancer: MpId, instancee: PuId) {
        let name = self.units[instancee.0].name.clone();
        let root = self.units[instancee.0]
            .root_module
            .expect("módulo raiz da unidade");
        self.bind_if_not_bound(instancer, &name, root);
    }

    /// `resolveNamesBetweenSpecAndExtention(extender, extendee)`.
    fn resolve_names_between_spec_and_extension(&mut self, extender: MpId, extendee: PuId) {
        let name = self.units[extendee.0].name.clone();
        let root = self.units[extendee.0]
            .root_module
            .expect("módulo raiz da unidade");
        self.bind_if_not_bound(extender, &name, root);
        for module in self.modules_indirectly_extending(extender) {
            self.resolve_names_between_module_and_extension(module, extendee);
        }
    }

    /// `resolveNamesBetweenModuleAndExtention(extenderModule, extendeeParseUnit)`.
    fn resolve_names_between_module_and_extension(&mut self, extender: MpId, extendee: PuId) {
        let extended = self.mods[extender.0].extended_names.clone();
        let instantiated = self.mods[extender.0].instantiated_names.clone();
        let root = self.units[extendee.0]
            .root_module
            .expect("módulo raiz da unidade");
        let inner_modules = self.mods[root.0].direct_inner.clone();
        for names in [&extended, &instantiated] {
            for name in names {
                for &inner in &inner_modules {
                    if *name == self.module_name_of(inner) {
                        self.bind_if_not_bound(extender, name, inner);
                        break;
                    }
                }
            }
        }
        for inner in self.mods[extender.0].direct_inner.clone() {
            self.resolve_names_between_module_and_extension(inner, extendee);
        }
    }
}

/// O texto das linhas de `location` (1-based, inclusivas): o recorte que o `Validator` monta ao ler
/// o arquivo, com o `loc.beginLine()`/`loc.endLine()` da árvore do módulo.
fn module_lines<'a>(text: &'a str, location: &Location) -> &'a str {
    let begin = location.begin_line.max(1) as usize;
    let end = location.end_line.max(0) as usize;
    let mut offset = 0;
    let mut start = 0;
    let mut finish = text.len();
    for (index, line) in text.split_inclusive('\n').enumerate() {
        if index + 1 == begin {
            start = offset;
        }
        if index + 1 == end {
            finish = offset + line.len();
        }
        offset += line.len();
    }
    &text[start.min(finish)..finish]
}

/// O texto traz um algoritmo PlusCal: a linha `--algorithm` ou `--fair algorithm` (o início de um
/// algoritmo, que a tradução sempre acompanha).
pub fn has_pluscal_algorithm(text: &str) -> bool {
    text.contains("--algorithm") || {
        text.match_indices("--fair").any(|(at, marker)| {
            text[at + marker.len()..]
                .trim_start_matches([' ', '\t'])
                .starts_with("algorithm")
        })
    }
}

#[cfg(test)]
mod pluscal_tests {
    use super::{has_pluscal_algorithm, module_lines};
    use crate::location::Location;

    #[test]
    fn an_algorithm_is_found_by_its_opening_line() {
        assert!(has_pluscal_algorithm("(*\n--algorithm Foo {\n*)"));
        assert!(has_pluscal_algorithm(
            "(* --fair algorithm Foo\nbegin end algorithm; *)"
        ));
        assert!(has_pluscal_algorithm("(*--fair\talgorithm X"));
        assert!(!has_pluscal_algorithm(
            "---- MODULE A ----\nVARIABLE x\n===="
        ));
        assert!(!has_pluscal_algorithm("\\* --fair enough\n"));
    }

    /// O recorte do módulo deixa de fora o algoritmo escrito antes do `---- MODULE`: o `Validator`
    /// só lê as linhas da árvore do módulo, e é por isso que `pcal/SyncCons` não sai com aviso.
    #[test]
    fn the_module_lines_leave_out_what_comes_before_the_module() {
        let text = "--algorithm T\nend algorithm\n---- MODULE A ----\nVARIABLE x\n====\n";
        let location = Location::new(Some("A".to_string()), 3, 1, 5, 4);
        assert_eq!(
            module_lines(text, &location),
            "---- MODULE A ----\nVARIABLE x\n====\n"
        );
    }
}
