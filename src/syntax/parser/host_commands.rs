use super::*;

impl<'a> Parser<'a> {
    pub(super) fn host_statement(
        &mut self,
        resource: Resource,
        mut word: String,
        position: Position,
    ) -> Result<Statement, Diagnostic> {
        if matches!(word.as_str(), "efface" | "montre") && self.take("toile") {
            word.push_str(" toile");
        } else if word == "efface" && self.take("tableau") {
            word.push_str(" tableau");
            return Ok(Statement::Host(
                Resource::Console,
                word,
                Vec::new(),
                position,
            ));
        } else if word == "joue" {
            self.take("le");
        } else if word == "photographie" {
            self.take("dans");
        } else if word == "tourne" && self.take("à") {
            if self.take("gauche") {
                word.push_str(" à gauche");
            } else if self.take("droite") {
                word.push_str(" à droite");
            }
        }
        if word == "observe" {
            return Ok(Statement::Command(
                word,
                vec![vec![Instruction::Literal(Value::Text(
                    self.raw_line().to_lowercase(),
                ))]],
                position,
            ));
        }
        if word == "déplace" {
            let actor = self.grouped_argument()?;
            let absolute = if self.take("vers") {
                true
            } else {
                self.require("de")?;
                false
            };
            let mut args = vec![actor];
            if absolute && self.take_one(&["la", "le"]) {
                let direction = self.name()?;
                self.require("de")?;
                word.push_str(" vers ");
                word.push_str(&direction);
                args.push(self.expression()?);
            } else {
                word.push_str(if absolute { " vers" } else { " de" });
                args.push(self.before_de(3)?);
                self.require("et")?;
                args.push(self.expression()?);
            }
            return Ok(Statement::Host(resource, word, args, position));
        }
        let mut args = self.command_arguments(&word)?;
        if matches!(word.as_str(), "attends" | "temporise") {
            let unit = if self.take_one(&["milliseconde", "millisecondes"]) {
                "millisecondes"
            } else {
                self.take_one(&["seconde", "secondes"]);
                "secondes"
            };
            args.push(vec![Instruction::Literal(Value::Text(unit.to_owned()))]);
        }
        Ok(Statement::Host(resource, word, args, position))
    }

    pub(super) fn group(&mut self) -> Result<Vec<Expr>, Diagnostic> {
        let mut expressions = vec![self.expression_level(1)?];
        while self.take("&") {
            expressions.push(self.expression_level(1)?);
        }
        Ok(expressions)
    }

    pub(super) fn values(&mut self) -> Result<Vec<Expr>, Diagnostic> {
        let mut values = vec![self.expression()?];
        while self.take(",") && !self.at_end() {
            values.push(self.expression()?);
        }
        Ok(values)
    }

    pub(super) fn command_arguments(&mut self, operation: &str) -> Result<Vec<Expr>, Diagnostic> {
        let mut args = Vec::new();
        let mut add_destination = false;
        while !self.at_end()
            && ![
                "sinon",
                "seconde",
                "secondes",
                "milliseconde",
                "millisecondes",
                "ferme",
                "§",
            ]
            .iter()
            .any(|word| self.matches(word))
        {
            if operation == "cherche" && args.len() == 1 {
                let start = self.current;
                self.take("la");
                if !self.take("position") || !self.take("de") {
                    self.current = start;
                }
            }
            if self.take("partir") {
                self.require("de")?;
            }
            self.take("de");
            let arg = if add_destination {
                add_destination = false;
                self.grouped_argument_with_attributes()?
            } else {
                self.grouped_argument()?
            };
            args.push(arg);
            if operation == "ajoute" && args.len() == 1 && self.take("dans") {
                add_destination = true;
                continue;
            }
            if !self.take_one(&[
                ",", "dans", "de", "par", "avec", "depuis", "à", "vers", "et", "en", "sur", "pour",
            ]) {
                break;
            }
        }
        Ok(args)
    }

    pub(super) fn grouped_argument_with_attributes(&mut self) -> Result<Expr, Diagnostic> {
        let pos = self.token().position;
        let attribute_de = std::mem::replace(&mut self.attribute_de, true);
        let result = self.expression_level(3);
        self.attribute_de = attribute_de;
        let mut values = vec![result?];
        while self.take("&") {
            let attribute_de = std::mem::replace(&mut self.attribute_de, true);
            let result = self.expression_level(3);
            self.attribute_de = attribute_de;
            values.push(result?);
        }
        if values.len() == 1 {
            Ok(values.remove(0))
        } else {
            Ok(vec![Instruction::Alternatives(values, pos)])
        }
    }
}
