use super::{Accept, EntityKind, Input, Interactive, MAX_GEN, Prompt, Result, Session, Spline, Step, Value, Vec2, added, bad, bool_or, number, other, points_param};


// =====================================================================================
// SPLINE by control vertices
// =====================================================================================

pub(super) fn run_spline_cv(s: &mut Session, p: &Value) -> Result<Value> {
    let mut c = points_param(p, "control").ok_or_else(|| bad("spline.cv", "`control` points are required"))?;
    if c.len() < 2 || c.len() > MAX_GEN {
        return Err(bad("spline.cv", "need 2+ control points"));
    }
    let closed = bool_or(p, "closed", false);
    if closed && let Some(f) = c.first().copied() {
        c.push(f);
    }
    let deg = p.get("degree").and_then(Value::as_u64).unwrap_or(3).clamp(1, 10) as usize;
    let mut sp = Spline::from_control(c, deg);
    sp.closed = closed;
    added(s.add_entity(EntityKind::Spline(sp))?)
}

#[derive(Default)]
pub(in crate::cmd) struct SplineCvM {
    pts: Vec<Vec2>,
    degree: Option<usize>,
    asking_degree: bool,
}

impl Interactive for SplineCvM {
    fn name(&self) -> &'static str {
        "SPLINE"
    }
    fn begin(&mut self, s: &mut Session) -> Result<Step> {
        s.echo(format!("Current settings: Method=CV   Degree={}", self.degree.unwrap_or(3)));
        Ok(Step::Continue)
    }
    fn prompt(&self, _s: &Session) -> Prompt {
        if self.asking_degree {
            return Prompt::new("Enter degree of spline", Accept::NUMBER).default(self.degree.unwrap_or(3).to_string());
        }
        match self.pts.len() {
            0 => Prompt::new("Specify first point", Accept::POINT).kw(&["Method", "Degree", "Object"]),
            1 => Prompt::new("Enter next point", Accept::POINT).base_opt(self.pts.last().copied()),
            2 => Prompt::new("Enter next point", Accept::POINT).kw(&["Undo"]).base_opt(self.pts.last().copied()),
            _ => Prompt::new("Enter next point", Accept::POINT).kw(&["Close", "Undo"]).base_opt(self.pts.last().copied()),
        }
    }
    fn input(&mut self, s: &mut Session, i: Input) -> Result<Step> {
        if self.asking_degree {
            if let Input::Text(t) = &i {
                let d = number(t)
                    .filter(|d| d.fract() == 0.0 && (1.0..=10.0).contains(d))
                    .ok_or_else(|| other("Degree must be a whole number from 1 to 10."))?;
                self.degree = Some(d as usize);
            }
            self.asking_degree = false;
            return Ok(Step::Continue);
        }
        let deg = self.degree.unwrap_or(3);
        match i {
            Input::Point(p) => {
                if self.pts.len() < MAX_GEN {
                    self.pts.push(p);
                }
                Ok(Step::Continue)
            }
            Input::Keyword(k) => {
                match k.as_str() {
                    "Degree" => self.asking_degree = true,
                    "Undo" => {
                        self.pts.pop();
                    }
                    "Close" => {
                        let mut c = self.pts.clone();
                        c.extend(self.pts.first().copied());
                        let mut sp = Spline::from_control(c, deg);
                        sp.closed = true;
                        s.add_entity(EntityKind::Spline(sp))?;
                        return Ok(Step::Done);
                    }
                    _ => return Err(other("Invalid option keyword.")),
                }
                Ok(Step::Continue)
            }
            Input::Enter => {
                if self.pts.len() >= 2 {
                    s.add_entity(EntityKind::Spline(Spline::from_control(self.pts.clone(), deg)))?;
                }
                Ok(Step::Done)
            }
            _ => Ok(Step::Continue),
        }
    }
    fn preview(&self, _s: &Session, c: Vec2) -> Vec<EntityKind> {
        if self.pts.is_empty() {
            return Vec::new();
        }
        let mut pts = self.pts.clone();
        pts.push(c);
        vec![EntityKind::Spline(Spline::from_control(pts, self.degree.unwrap_or(3)))]
    }
}
