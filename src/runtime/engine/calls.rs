use super::*;

impl Runtime {
    pub fn call(&mut self, name: &str, args: Vec<Place>, pos: Position) -> Outcome<Option<Value>> {
        self.invoke(name, args, None, pos)
    }

    pub fn method(
        &mut self,
        receiver: Place,
        name: &str,
        args: Vec<Place>,
        pos: Position,
    ) -> Outcome<Option<Value>> {
        let attached = receiver.has_method(name, pos)?;
        let mut declared = false;
        if let Value::Species { name: kind, .. } = receiver.read(pos)? {
            let mut current = Some(kind.as_str());
            let mut remaining = self.program.species.len() + 1;
            while let Some(kind) = current {
                if remaining == 0 {
                    return Err(pos.error("cycle d’héritage"));
                }
                remaining -= 1;
                if self
                    .program
                    .methods
                    .iter()
                    .any(|(species, methods)| species == kind && methods.iter().any(|m| m == name))
                {
                    declared = true;
                    break;
                }
                current = self
                    .program
                    .species
                    .iter()
                    .find(|s| s.name == kind)
                    .and_then(|s| s.parent.as_deref());
            }
        }
        if !attached && !declared {
            let operands: Vec<_> = std::iter::once(receiver).chain(args).collect();
            let values = operands
                .iter()
                .map(|p| p.read(pos))
                .collect::<Outcome<Vec<_>>>()?;
            if let Some(value) = self.internal_method(name, &values, pos)? {
                return Ok(Some(value));
            }
            let actors = operands.iter().map(Place::reference).collect::<Vec<_>>();
            let result = self
                .host
                .method(name, &values, &actors)
                .map_err(|e| pos.error(e.to_string()))?;
            for (index, value) in result.updates {
                operands
                    .get(index)
                    .ok_or_else(|| pos.error("indice de paramètre du service invalide"))?
                    .write(value, pos)?;
            }
            return Ok(result.value);
        }
        self.invoke(name, args, Some(receiver), pos)
    }

    pub fn attach(&mut self, args: &[Expr], pos: Position) -> Outcome<()> {
        let [method, dest] = args else {
            return Err(pos.error("deux paramètres attendus"));
        };
        let [Instruction::Actor(name, _)] = method.as_slice() else {
            return Err(pos.error("nom attendu"));
        };
        let target = self.target(dest, pos)?;
        if self.program.function(name).is_some() {
            target.add_method(name.clone(), pos)?;
        } else {
            let mut value = target.read(pos)?;
            let Value::Species { attributes, .. } = &mut value else {
                return Err(pos.error("espèce attendue"));
            };
            let attr = self.eval(method)?;
            if let Some(slot) = attributes.iter_mut().find(|(key, _)| key == name) {
                slot.1 = attr;
            } else {
                attributes.push((name.clone(), attr));
            }
            target.write(value, pos)?;
        }
        Ok(())
    }

    fn invoke(
        &mut self,
        name: &str,
        args: Vec<Place>,
        receiver: Option<Place>,
        pos: Position,
    ) -> Outcome<Option<Value>> {
        let flow = self.invoke_once(name, args, receiver, pos, &[])?;
        self.finish_call(flow)
    }

    pub(super) fn finish_call(&mut self, mut flow: Flow) -> Outcome<Option<Value>> {
        while let Flow::Jump(name, p) = flow {
            flow = self.invoke_once(&name, vec![], None, p, &[])?;
        }
        match flow {
            Flow::Return(v) => Ok(v),
            Flow::Break(p) => Err(p.error("aucune boucle à interrompre")),
            _ => Ok(None),
        }
    }

    pub(super) fn invoke_once(
        &mut self,
        name: &str,
        args: Vec<Place>,
        receiver: Option<Place>,
        pos: Position,
        prompted: &[String],
    ) -> Outcome<Flow> {
        pos.check_depth(self.calls)?;
        if let Some((params, expr)) = self
            .lambdas
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .cloned()
        {
            if params.len() != args.len() {
                return Err(pos.error("nombre de paramètres incorrect"));
            }
            self.scopes.push(params.into_iter().zip(args).collect());
            self.calls += 1;
            let result = self.eval(&expr);
            self.calls -= 1;
            self.scopes.pop();
            return result.map(|v| Flow::Return(Some(v)));
        }
        let program = Arc::clone(&self.program);
        let function = program
            .function(name)
            .ok_or_else(|| pos.error(format!("fonction « {name} » inconnue")))?;
        let mut frame = parameter_frame(function, args)
            .ok_or_else(|| pos.error("nombre de paramètres incorrect"))?;
        if let Some(obj) = receiver {
            frame.insert("moi".into(), obj);
        }
        let caller = self.scopes.split_off(1);
        self.scopes.push(frame);
        self.lambdas.push(HashMap::new());
        self.calls += 1;
        let result = self.execute_statements(&function.body, prompted);
        self.calls -= 1;
        self.lambdas.pop();
        self.scopes.pop();
        self.scopes.extend(caller);
        result
    }

    pub fn observe(&mut self, filter: Option<&str>) -> Outcome<()> {
        let mut result = Ok(());
        while let Some(index) = self
            .pending
            .iter()
            .position(|(name, _)| filter.is_none_or(|f| f == name))
        {
            let (_, job) = self.pending.remove(index).unwrap();
            let joined = job.join().unwrap_or_else(|_| {
                Err(Position { line: 1, column: 1 }.error("arrêt inattendu du paragraphe"))
            });
            if result.is_ok() && !self.host.cancelled() {
                result = joined;
            }
        }
        result
    }

    pub(super) fn spawn(&mut self, name: &str, args: &[Expr], pos: Position) -> Outcome<()> {
        if self.program.function(name).is_none() {
            return Err(pos.error(format!("fonction « {name} » inconnue")));
        }
        let args = self.arguments(args)?;
        let mut job = Runtime {
            host: self.host.clone(),
            book: self.book.clone(),
            title: self.title.clone(),
            program: self.program.clone(),
            scopes: vec![self.scopes[0].clone()],
            templates: self.templates.clone(),
            jokers: vec![],
            calls: 0,
            created: None,
            stopped: false,
            precision: self.precision,
            radians: self.radians,
            indirection: 0,
            events: false,
            lambdas: vec![self.lambdas[0].clone()],
            pending: VecDeque::new(),
            imports: self.imports.clone(),
            loading: self.loading.clone(),
            output_buffer: String::with_capacity(128),
        };
        let function = name.to_owned();
        let handle = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let result = job.call(&function, args, pos).map(|_| ());
                let children = job.observe(None);
                result.and(children)
            })
            .map_err(|e| pos.error(e.to_string()))?;
        self.pending.push_back((name.to_owned(), handle));
        Ok(())
    }
}
