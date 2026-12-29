use super::*;

impl Runtime {
    pub(super) fn book_call(
        &mut self,
        name: &str,
        function: &str,
        args: &[Expr],
        pos: Position,
    ) -> Outcome<()> {
        let args = self.arguments(args)?;
        let key = (self.book.clone(), name.to_owned());
        let imported = self
            .imports
            .get(&key)
            .cloned()
            .ok_or_else(|| pos.error(format!("livre « {name} » inconnu")))?;
        let saved_title = std::mem::replace(&mut self.title, imported.title);
        let saved_book = std::mem::replace(&mut self.book, imported.source);
        let saved_program = std::mem::replace(&mut self.program, imported.program);
        let saved_scopes = std::mem::replace(&mut self.scopes, vec![imported.globals]);
        let saved_templates = std::mem::replace(&mut self.templates, imported.templates);
        let result = self
            .call(function, args, pos)
            .map_err(|error| error.with_source(&self.book));
        let title = std::mem::replace(&mut self.title, saved_title);
        let source = std::mem::replace(&mut self.book, saved_book);
        let program = std::mem::replace(&mut self.program, saved_program);
        let globals = std::mem::replace(&mut self.scopes, saved_scopes).remove(0);
        let templates = std::mem::replace(&mut self.templates, saved_templates);
        self.imports.insert(
            key,
            ImportedBook {
                source,
                title,
                program,
                globals,
                templates,
            },
        );
        result.map(|_| ())
    }
}
