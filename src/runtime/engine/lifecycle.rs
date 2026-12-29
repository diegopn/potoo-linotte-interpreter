use super::*;

fn default_title(source: &str) -> String {
    std::path::Path::new(source)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Livre sans nom".into())
}

pub(super) fn run_book(book: &str, program: Program, host: Proxy) -> Outcome<()> {
    let events = host.poll_events();
    let mut rt = Runtime {
        book: book.to_owned(),
        title: default_title(book),
        program: Arc::new(program),
        host,
        scopes: vec![Scope::new()],
        templates: Scope::new(),
        jokers: Vec::new(),
        created: None,
        calls: 0,
        stopped: false,
        precision: None,
        radians: false,
        indirection: 0,
        events,
        lambdas: vec![HashMap::new()],
        pending: VecDeque::new(),
        imports: HashMap::new(),
        loading: Vec::new(),
        output_buffer: String::with_capacity(128),
    };
    let result = rt.start();
    let flush_before_join = rt.host.flush().map_err(output_error);
    if result.is_err() || flush_before_join.is_err() || rt.stopped {
        rt.host.cancel();
    }
    let joined = rt.observe(None);
    let flush_after_join = rt.host.flush().map_err(output_error);
    result
        .and(flush_before_join)
        .and(joined)
        .and(flush_after_join)
}

fn output_error(error: std::io::Error) -> Diagnostic {
    Position { line: 1, column: 1 }.error(error.to_string())
}

impl Runtime {
    pub(super) fn start(&mut self) -> Outcome<()> {
        self.initialize()?;
        let program = Arc::clone(&self.program);
        let pos = Position { line: 1, column: 1 };
        if program
            .main
            .iter()
            .all(|s| matches!(s, Statement::Declare { .. }))
            && let Some(first) = program.functions.first()
        {
            self.execute(&program.main)?;
            let mut args = Vec::new();
            let params = parameters(first);
            for name in &params {
                self.host
                    .prompt(format!("Quelle est la valeur de l'acteur '{name}' ?\n").as_bytes())
                    .map_err(|e| first.position.error(e.to_string()))?;
                let raw = self
                    .host
                    .read(name, &Value::Text(String::new()))
                    .map_err(|e| first.position.error(e.to_string()))?
                    .unwrap_or_default();
                let value = crate::number::parse_number(&raw, first.position)
                    .map(Value::Number)
                    .unwrap_or(Value::Text(raw));
                args.push(Place::literal(value));
            }
            let flow = self.invoke_once(&first.name, args, None, first.position, &params)?;
            if let Some(result) = self.finish_call(flow)? {
                self.print(&result, first.position)?;
            }
        } else {
            match self.execute(&program.main)? {
                Flow::Return(Some(value)) => self.print(&value, pos)?,
                Flow::Jump(name, p) => {
                    self.call(&name, vec![], p)?;
                }
                Flow::Break(p) => return Err(p.error("aucune boucle à interrompre")),
                _ => {}
            }
        }
        self.observe(None)?;
        while self.process_event(true, pos)? {}
        Ok(())
    }
}

impl Runtime {
    fn initialize(&mut self) -> Outcome<()> {
        let program = self.program.clone();
        if !program.transcript.is_empty() {
            self.host
                .transcript(&self.book, &program.transcript)
                .map_err(|e| Position { line: 1, column: 1 }.error(e.to_string()))?;
        }
        for (alias, path, pos) in &program.imports {
            let id = (self.book.clone(), alias.clone());
            if self.imports.contains_key(&id) {
                return Err(pos.error(format!("livre « {alias} » déjà déclaré")));
            }
            let (book, source) = self
                .host
                .load(&self.book, path)
                .map_err(|e| pos.error(e.to_string()))?;
            if self.loading.contains(&book) || book == self.book {
                return Err(pos.error("référence circulaire entre livres"));
            }
            pos.check_depth(self.loading.len())?;
            let imported =
                Arc::new(parser::parse(&source).map_err(|error| error.with_source(&book))?);
            self.loading.push(self.book.clone());
            let saved_book = std::mem::replace(&mut self.book, book.clone());
            let saved_title = std::mem::replace(&mut self.title, default_title(&book));
            let saved_program = std::mem::replace(&mut self.program, imported.clone());
            let saved_scopes = std::mem::replace(&mut self.scopes, vec![Scope::new()]);
            let saved_templates = std::mem::take(&mut self.templates);
            let result = self.initialize().and_then(|_| {
                for statement in &imported.main {
                    if let Statement::Command(op, args, p) = statement
                        && op == "nomme"
                    {
                        self.command(op, args, *p)?;
                    }
                }
                Ok(())
            });
            let result = result.map_err(|error| error.with_source(&book));
            let globals = std::mem::replace(&mut self.scopes, saved_scopes).remove(0);
            let templates = std::mem::replace(&mut self.templates, saved_templates);
            self.book = saved_book;
            let title = std::mem::replace(&mut self.title, saved_title);
            self.program = saved_program;
            self.loading.pop();
            result?;
            self.imports.insert(
                id,
                ImportedBook {
                    source: book,
                    title,
                    program: imported,
                    globals,
                    templates,
                },
            );
        }
        self.execute(&program.templates)?;
        self.templates = std::mem::take(&mut self.scopes[0]);
        self.execute(&program.global)?;
        Ok(())
    }
}
