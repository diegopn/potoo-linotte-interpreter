use super::*;

impl<'a> Parser<'a> {
    pub(super) fn statement(&mut self, depth: usize) -> Result<Statement, Diagnostic> {
        let position = self.token().position;
        position.check_depth(depth)?;
        if self.take("si") {
            let condition = self.condition()?;
            let yes = self.body(depth + 1, position, true)?;
            let no = self.alternative(depth + 1, position)?;
            return Ok(Statement::If(condition, yes, no, position));
        }
        if self.take("tant") {
            self.require("que")?;
            let condition = self.condition()?;
            return Ok(Statement::Loop(
                Loop::While(condition),
                self.body(depth + 1, position, false)?,
                position,
            ));
        }
        if self.take_one(&["pour", "de"]) {
            let anonymous = matches!(self.tokens[self.current - 1].kind, Kind::Word(word) if word.eq_ignore_ascii_case("de"));
            self.take("chaque");
            let first = self.before_de(0)?;
            let spec = if anonymous || self.take("de") {
                let (actor, start) = if anonymous {
                    (None, first)
                } else {
                    (Some(first), self.expression()?)
                };
                if self.take("à") {
                    let end = self.expression()?;
                    let next = if self.take("suivant") {
                        Some(self.expression()?)
                    } else {
                        None
                    };
                    Loop::Range {
                        actor,
                        start,
                        end,
                        next,
                        position,
                    }
                } else if let Some(actor) = actor {
                    Loop::Each {
                        actor: Some(actor),
                        source: start,
                        position,
                    }
                } else {
                    return Err(position.error("borne finale de boucle attendue"));
                }
            } else {
                Loop::Each {
                    actor: None,
                    source: first,
                    position,
                }
            };
            return Ok(Statement::Loop(
                spec,
                self.body(depth + 1, position, false)?,
                position,
            ));
        }
        if self.take("essaie") {
            let yes = self.body(depth + 1, position, true)?;
            let no = self
                .alternative(depth + 1, position)?
                .ok_or_else(|| position.error("« sinon » attendu après « essaie »"))?;
            return Ok(Statement::Try(yes, no, position));
        }
        if self.take(":") {
            return Ok(Statement::Block(
                self.body(depth + 1, position, false)?,
                position,
            ));
        }
        if self.take("affiche") {
            let args = self.group()?;
            self.take("!");
            return Ok(Statement::Print(args, position));
        }
        if self.take("_") {
            return Ok(Statement::RawPrint(self.raw_line(), position));
        }
        if self.take("demande") {
            return Ok(Statement::Ask(self.group()?, position));
        }
        if self.take("retourne") {
            return Ok(Statement::Return(Some(self.expression()?), position));
        }
        if self.take("reviens") {
            return Ok(Statement::Return(None, position));
        }
        if self.take("interromps") {
            self.take("boucle");
            return Ok(Statement::Break(position));
        }
        if self.take("termine") {
            return Ok(Statement::Stop(position));
        }
        if self.take("crée") {
            let name = self.expression()?;
            if !self.take_one(&["un", "une"]) {
                return Err(position.error("rôle d’acteur attendu"));
            }
            self.take("acteur");
            return Ok(Statement::Create(name, self.role()?, position));
        }
        if self.matches("ne") || self.matches("fais") {
            let start = self.current;
            let remove = self.take("ne");
            if self.take("fais") {
                if remove {
                    self.require("plus")?;
                }
                if self.take("réagir") {
                    let actor = self.grouped_argument()?;
                    self.require("à")?;
                    let event = self.expression()?;
                    let mut args = vec![actor, event];
                    if !remove {
                        self.require("pour")?;
                        args.push(vec![Instruction::Literal(Value::Text(self.raw_line()))]);
                    }
                    return Ok(Statement::Host(
                        Resource::Graphics,
                        if remove {
                            "ne fais plus réagir"
                        } else {
                            "fais réagir"
                        }
                        .into(),
                        args,
                        position,
                    ));
                }
            }
            self.current = start;
        }
        if self.take("va") {
            self.require("vers")?;
            return Ok(Statement::Jump(self.name()?, position));
        }
        if self.take("appelle") {
            let name = self.name()?;
            let args = if self.take("avec") {
                self.values()?
            } else {
                Vec::new()
            };
            return Ok(Statement::Spawn(name, args, position));
        }
        if self.take_one(&["évoque", "evoque", "fais"]) {
            let save = self.current;
            if self.take("le") && self.take("café") {
                return Ok(Statement::Command("fais le café".into(), vec![], position));
            }
            self.current = save;
            return Ok(Statement::Call(self.expression()?, position));
        }
        if self.take("parcours") {
            let name = self.name()?;
            if self.take("de") {
                let book = self.name()?;
                let args = if self.take("avec") {
                    self.values()?
                } else {
                    Vec::new()
                };
                return Ok(Statement::BookCall(book, name, args, position));
            }
            let args = if self.take("avec") {
                self.values()?
            } else if self.take("(") {
                self.arguments(")", 0)?
            } else {
                Vec::new()
            };
            return Ok(Statement::Call(
                vec![Instruction::Call(name, args, position)],
                position,
            ));
        }
        let start = self.current;
        if let Kind::Word(word) = self.token().kind {
            let word = word.to_lowercase();
            if let Some(resource) = resource_verb(&word) {
                self.advance();
                return self.host_statement(resource, word, position);
            }
            if is_command(&word) {
                self.advance();
                if word == "nomme" {
                    return Ok(Statement::Command(
                        word,
                        vec![vec![Instruction::Literal(Value::Text(self.raw_line()))]],
                        position,
                    ));
                }
                if word == "vide" && self.take("les") {
                    self.require("touches")?;
                    return Ok(Statement::Host(
                        Resource::Graphics,
                        "vide les touches".into(),
                        vec![],
                        position,
                    ));
                }
                let arguments = self.command_arguments(&word)?;
                return Ok(Statement::Command(word, arguments, position));
            }
        }
        if self.take("~") {
            return Ok(Statement::Command(
                "~".into(),
                vec![vec![Instruction::Literal(Value::Text(self.raw_line()))]],
                position,
            ));
        }
        self.take("§");
        let input = self.take("*");
        if let Ok(first) = self.name() {
            let mut actors = vec![first];
            while self.take("&") {
                if let Ok(name) = self.name() {
                    actors.push(name);
                } else {
                    break;
                }
            }
            let role = if self.take_one(&["est", "::"]) {
                self.take_one(&["un", "une", "des"]);
                if self.take("lambda") {
                    let mut parameters = vec![self.name()?];
                    while self.take("|") {
                        parameters.push(self.name()?);
                    }
                    if !self.take_one(&["<-", "valant"]) {
                        return Err(position.error("valeur de lambda attendue"));
                    }
                    if actors.len() != 1 {
                        return Err(position.error("nom de lambda attendu"));
                    }
                    return Ok(Statement::Lambda(
                        actors.remove(0),
                        parameters,
                        self.expression()?,
                        position,
                    ));
                }
                Some(self.role()?)
            } else if self.matches("valant") || self.matches("<-") {
                Some(Role::Dynamic)
            } else {
                None
            };
            if let Some(role) = role {
                let value = if self.take_one(&["valant", "<-", "ex", "contenant"]) {
                    Initial::Values(self.values()?)
                } else if self.take("depuis") {
                    Initial::File(self.expression()?)
                } else if matches!(role, Role::Species(_)) && self.take(",") {
                    Initial::Attributes(self.attributes()?)
                } else {
                    self.take("asupprimer");
                    Initial::Default
                };
                return Ok(Statement::Declare {
                    actors,
                    role,
                    value,
                    input,
                    position,
                });
            }
        }
        self.current = start;
        let mut targets = vec![self.expression_level(4)?];
        while self.take("&") {
            targets.push(self.expression_level(4)?);
        }
        let value = if targets.len() == 1 {
            targets.remove(0)
        } else {
            vec![Instruction::Alternatives(targets, position)]
        };
        let op = if self.take("+=") {
            Some(Some(Binary::Add))
        } else if self.take("-=") {
            Some(Some(Binary::Subtract))
        } else if self.take_one(&["prend", "vaut", "="]) {
            Some(None)
        } else {
            None
        };
        if let Some(op) = op {
            return Ok(Statement::Assign {
                actor: value,
                values: self.values()?,
                op,
                position,
            });
        }
        self.current = start;
        let values = self.group()?;
        if self.take("!") {
            return Ok(Statement::Print(values, position));
        }
        if self.take("?") {
            return Ok(Statement::Ask(values, position));
        }
        if values.len() == 1 {
            let value = values.into_iter().next().expect("one expression");
            if matches!(
                value.last(),
                Some(Instruction::Call(..) | Instruction::Method(..))
            ) {
                return Ok(Statement::Call(value, position));
            }
            if let [Instruction::Actor(name, _)] = value.as_slice() {
                return Ok(Statement::Call(
                    vec![Instruction::Call(name.clone(), Vec::new(), position)],
                    position,
                ));
            }
        }
        Err(position.error("instruction attendue"))
    }

    pub(super) fn role(&mut self) -> Result<Role, Diagnostic> {
        if self.take_one(&["nombre", "nombres", "drapeau", "drapeaux"]) {
            Ok(Role::Number)
        } else if self.take_one(&["texte", "textes"]) {
            Ok(Role::Text)
        } else if self.take_one(&["casier", "casiers"]) {
            if self.take("de") {
                let role = if self.take_one(&["casier", "casiers"]) {
                    Role::Casier(None)
                } else {
                    self.role()?
                };
                Ok(Role::Casier(Some(Box::new(role))))
            } else {
                Ok(Role::Casier(None))
            }
        } else {
            Ok(Role::Species(self.name()?))
        }
    }
}
