use super::*;

impl<'a> Parser<'a> {
    pub(super) fn attributes(&mut self) -> Result<Vec<(String, Expr)>, Diagnostic> {
        let mut attributes = Vec::new();
        loop {
            self.skip_lines();
            self.take("il");
            self.take("a");
            let name = self.name()?;
            if !self.take_one(&["prend", "vaut", "="]) {
                return Err(self.token().position.error("valeur d’attribut attendue"));
            }
            attributes.push((name, self.expression()?));
            if !self.take(",") {
                return Ok(attributes);
            }
        }
    }

    pub(super) fn condition(&mut self) -> Result<Condition, Diagnostic> {
        let position = self.token().position;
        let left = self.expression()?;
        if self.take("contient") {
            return Ok(Condition::Contains(left, self.expression()?, position));
        }
        if self.take("est") {
            if self.take("en") {
                self.require("collision")?;
                self.require("avec")?;
                return Ok(Condition::Collision(left, self.expression()?, position));
            }
            let start = self.current;
            let invert = self.take("non");
            if self.take("vide") {
                return Ok(Condition::Empty(left, invert, position));
            }
            self.current = start;
            let mut comparison = Comparison::Equal;
            if self.take_one(&["différent", "différente"]) {
                self.require("de")?;
                comparison = Comparison::Unequal;
            } else if self.matches("plus") || self.matches("moins") {
                let less = self.take("moins");
                if !less {
                    self.require("plus")?;
                }
                if self.take_one(&["grand", "grande"]) {
                    comparison = Comparison::Greater;
                } else {
                    if !self.take_one(&["petit", "petite"]) {
                        return Err(position.error("comparaison attendue"));
                    }
                    comparison = Comparison::Less;
                }
                if less {
                    comparison = match comparison {
                        Comparison::Less => Comparison::Greater,
                        _ => Comparison::Less,
                    };
                }
                if self.take("ou") {
                    self.take_one(&["égal", "égale"]);
                    comparison = match comparison {
                        Comparison::Greater => Comparison::GreaterEqual,
                        _ => Comparison::LessEqual,
                    };
                }
                self.take_one(&["que", "à"]);
            } else if self.take_one(&["égal", "égale"]) {
                self.require("à")?;
            }
            let mut result = left;
            result.extend(self.expression()?);
            result.push(Instruction::Binary(Binary::Compare(comparison), position));
            return Ok(Condition::Truth(result, position));
        }
        Ok(Condition::Truth(left, position))
    }
}
