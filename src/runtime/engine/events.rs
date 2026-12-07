use super::*;
use crate::EventArgument;

impl Runtime {
    pub(super) fn process_event(&mut self, at_end: bool, pos: Position) -> Outcome<bool> {
        if !self.events || self.host.cancelled() {
            return Ok(false);
        }
        let Some(event) = self
            .host
            .event(at_end)
            .map_err(|e| pos.error(e.to_string()))?
        else {
            return Ok(false);
        };
        let args = event
            .arguments
            .into_iter()
            .map(|arg| match arg {
                EventArgument::Value(v) => {
                    let role = v.role();
                    Ok(Place::new(v, role))
                }
                EventArgument::Actor(reference) => {
                    let mut place = self
                        .scopes
                        .iter()
                        .rev()
                        .flat_map(|s| s.values())
                        .chain(self.jokers.iter().rev())
                        .find(|place| {
                            !place.is_removed()
                                && place.reference().is_some_and(|b| b.id == reference.id)
                        })
                        .cloned()
                        .ok_or_else(|| pos.error("acteur d’événement hors de portée"))?;
                    place.path = reference.path;
                    Ok(place)
                }
            })
            .collect::<Outcome<Vec<_>>>()?;
        self.events = false;
        let result = self.call(&event.paragraph, args, pos);
        self.events = true;
        result.map(|_| true)
    }
}
