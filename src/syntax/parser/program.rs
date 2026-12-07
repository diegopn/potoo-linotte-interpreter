use super::*;

impl<'a> Parser<'a> {
    pub(super) fn program(&mut self) -> Result<Program, Diagnostic> {
        let mut program = Program {
            global: Vec::new(),
            main: Vec::new(),
            functions: Vec::new(),
            function_order: Vec::new(),
            templates: Vec::new(),
            species: Vec::new(),
            methods: Vec::new(),
            imports: Vec::new(),
            transcript: Vec::new(),
        };
        let mut section = "";
        loop {
            self.skip_lines();
            let position = self.token().position;
            if self.token().kind == Kind::Eof {
                let mut function_order = (0..program.functions.len()).collect::<Vec<_>>();
                function_order.sort_unstable_by(|&left, &right| {
                    program.functions[left]
                        .name
                        .cmp(&program.functions[right].name)
                        .then_with(|| left.cmp(&right))
                });
                program.function_order = function_order;
                return Ok(program);
            }
            if position.column == 1 {
                let start = self.current;
                if let Some(header) = ["bibliothèque", "globale", "espèces", "prototype", "tests"]
                    .into_iter()
                    .find(|header| self.take(header))
                    && self.at_end()
                {
                    section = header;
                    continue;
                }
                self.current = start;
                if matches!(self.token().kind, Kind::Word(_))
                    && let Ok(name) = self.name()
                    && self.take(":")
                {
                    let parameters = if self.at_end() {
                        Vec::new()
                    } else {
                        self.names()?
                    };
                    self.line_end()?;
                    program.functions.push(Function {
                        name,
                        parameters,
                        body: Vec::new(),
                        position,
                    });
                    section = "function";
                    continue;
                }
                self.current = start;
                section = "";
            }
            match section {
                "bibliothèque" => {
                    let name = self.name()?;
                    self.require("référence")?;
                    let path = if let Kind::Text(text) = self.token().kind {
                        self.advance();
                        text.to_owned()
                    } else {
                        self.raw_line()
                    };
                    if path.is_empty() {
                        return Err(position.error("référence de livre attendue"));
                    }
                    program.imports.push((name, path, position));
                }
                "globale" => program.global.push(self.statement(0)?),
                "espèces" | "prototype" => {
                    let before = self.current;
                    let explicit = self.take_one(&["espèce", "type"]);
                    let proposed = self.name().ok().filter(|_| self.take("propose"));
                    if let Some(species) = proposed {
                        program.methods.push((species, self.names()?));
                    } else if explicit {
                        self.current = before + 1;
                        let name = self.name()?;
                        let parent = if self.take("hérite") {
                            self.require("de")?;
                            let parent = self.name()?;
                            self.take("et");
                            Some(parent)
                        } else {
                            None
                        };
                        let attributes = if self.take("contient") {
                            self.names()?
                        } else {
                            Vec::new()
                        };
                        program.species.push(Species {
                            name,
                            parent,
                            attributes,
                            position,
                        });
                    } else {
                        self.current = before;
                        program.templates.push(self.statement(0)?);
                    }
                }
                "tests" => {
                    let input = self.matches(">");
                    if !self.take_one(&["<", ">"]) {
                        return Err(position.error("entrée ou sortie de test attendue"));
                    }
                    program.transcript.push((input, self.raw_line()));
                }
                "function" => {
                    let statement = self.statement(0)?;
                    program
                        .functions
                        .last_mut()
                        .expect("active paragraph")
                        .body
                        .push(statement);
                }
                _ => program.main.push(self.statement(0)?),
            }
            self.line_end()?;
        }
    }

    pub(super) fn closing(&mut self) -> bool {
        if self.matches("§")
            && matches!(
                self.tokens.get(self.current + 1).map(|t| t.kind),
                Some(Kind::EndLine | Kind::Eof)
            )
        {
            self.advance();
            return true;
        }
        let start = self.current;
        if self.take("ferme") && (self.at_end() || self.matches("sinon")) {
            true
        } else {
            self.current = start;
            false
        }
    }

    pub(super) fn block(
        &mut self,
        depth: usize,
        opening: Position,
        alternatives: bool,
    ) -> Result<Body, Diagnostic> {
        let mut statements = Vec::new();
        loop {
            self.skip_lines();
            if self.closing() || (alternatives && (self.matches("sinon") || self.matches("xsinon")))
            {
                return Ok(Body {
                    scoped: true,
                    statements,
                });
            }
            if self.token().kind == Kind::Eof {
                return Err(opening.error("bloc sans « ferme »"));
            }
            statements.push(self.statement(depth)?);
            self.line_end()?;
        }
    }

    pub(super) fn body(
        &mut self,
        depth: usize,
        opening: Position,
        alternatives: bool,
    ) -> Result<Body, Diagnostic> {
        self.take(",");
        if self.at_end() {
            self.block(depth, opening, alternatives)
        } else {
            Ok(Body {
                scoped: false,
                statements: vec![self.statement(depth)?],
            })
        }
    }

    pub(super) fn alternative(
        &mut self,
        depth: usize,
        position: Position,
    ) -> Result<Option<Body>, Diagnostic> {
        let end = self.current;
        self.skip_lines();
        if self.take_one(&["sinon", "xsinon"]) {
            Ok(Some(self.body(depth, position, false)?))
        } else {
            self.current = end;
            Ok(None)
        }
    }
}
