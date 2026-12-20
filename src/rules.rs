//! Gameplay callbacks for Signal Run and the scene builder. No filesystem, import, or host handles.
use super::*;
use mlua::{ChunkMode, HookTriggers, Lua, StdLib, Table};
pub const EXAMPLE: &str = r#"local bonus = 0
return function(event, t, dt, x, y, left)
    if event == "collect" then
        bonus = bonus + 1
        return {points = 25 * bonus}
    elseif event == "update" then
        return {speed = 4.5 + bonus * 0.3,
                patrol = 1 + 0.1 * math.sin(t)}
    elseif event == "win" then
        return {points = 100}
    end
end"#;
pub struct Runtime {
    callback: mlua::Function,
    lua: Lua,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub speed: f32,
    pub movement: Option<f32>,
    pub jump: Option<f32>,
    pub patrol: f32,
    pub points: u32,
}
impl Default for Action {
    fn default() -> Self {
        Self {
            speed: 4.5,
            movement: None,
            jump: None,
            patrol: 1.,
            points: 0,
        }
    }
}
fn budget(lua: &Lua) {
    lua.set_hook(HookTriggers::new().every_nth_instruction(25_000), |_, _| {
        Err(mlua::Error::runtime("Instruction limit reached"))
    });
}
impl Runtime {
    fn new(code: &str) -> mlua::Result<Self> {
        if code.len() > 16384 {
            return Err(mlua::Error::runtime("Maximum script size is 16 KiB"));
        }
        let lua = Lua::new_with(StdLib::MATH, Default::default())?;
        lua.set_memory_limit(1024 * 1024)?;
        budget(&lua);
        let env = lua.create_table()?;
        env.set("math", lua.globals().get::<Table>("math")?)?;
        let callback = lua
            .load(code)
            .set_name("rules")
            .set_mode(ChunkMode::Text)
            .set_environment(env)
            .eval::<mlua::Function>()?;
        Ok(Self { callback, lua })
    }
    fn call(&self, event: &str, t: f32, dt: f32, pos: Vec2, left: usize) -> mlua::Result<Action> {
        budget(&self.lua);
        let Some(out) = self
            .callback
            .call::<Option<Table>>((event, t, dt, pos.x, pos.y, left))?
        else {
            return Ok(Action::default());
        };
        let movement = out.get::<Option<f32>>("speed")?;
        let speed = movement.unwrap_or(4.5);
        let jump = out.get::<Option<f32>>("jump")?;
        let patrol = out.get::<Option<f32>>("patrol")?.unwrap_or(1.);
        let points = out.get::<Option<u32>>("points")?.unwrap_or(0);
        if !speed.is_finite() || !patrol.is_finite() || jump.is_some_and(|v| !v.is_finite()) {
            return Err(mlua::Error::runtime("Expected finite speeds"));
        }
        Ok(Action {
            movement: movement.map(|v| v.clamp(0., 10.)),
            jump: jump.map(|v| v.clamp(1., 16.)),
            speed: speed.clamp(0., 10.),
            patrol: patrol.clamp(0., 2.),
            points: points.min(10000),
        })
    }
}
#[derive(Default)]
pub struct Rules {
    pub saved: String,
    draft: String,
    vm: Option<Runtime>,
    pub error: String,
    pub score: u32,
    open: bool,
    enabled: bool,
}
impl Rules {
    pub fn load(&mut self, source: String, player: bool) {
        self.saved = source.clone();
        self.draft = source;
        self.enabled = player && !self.saved.is_empty();
        self.restart();
    }
    pub fn restart(&mut self) {
        self.score = 0;
        self.vm = None;
        if self.enabled {
            match Runtime::new(&self.saved) {
                Ok(vm) => {
                    self.vm = Some(vm);
                    self.error.clear()
                }
                Err(e) => self.fail(e),
            }
        }
    }
    fn fail(&mut self, e: mlua::Error) {
        self.error = format!(
            "Rules disabled. {}",
            e.to_string().chars().take(240).collect::<String>()
        );
        self.vm = None;
        self.enabled = false;
    }
    pub fn event(&mut self, event: &str, t: f32, dt: f32, pos: Vec2, left: usize) -> Action {
        let Some(vm) = &self.vm else {
            return Action::default();
        };
        match vm.call(event, t, dt, pos, left) {
            Ok(a) => {
                if event != "update" {
                    self.score = self.score.saturating_add(a.points);
                }
                a
            }
            Err(e) => {
                self.fail(e);
                Action::default()
            }
        }
    }
    pub fn window(&mut self, ctx: &egui::Context) -> bool {
        let mut restart = false;
        let mut open = self.open;
        egui::Window::new("Gameplay rules")
            .open(&mut open)
            .default_width(475.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label("Apply trusted Lua only. Saved code runs in the exported player.");
                ui.small("Events   start  /  update  /  collect  /  win  /  loss");
                ui.add(
                    egui::TextEdit::multiline(&mut self.draft)
                        .code_editor()
                        .desired_rows(14)
                        .desired_width(f32::INFINITY)
                        .char_limit(16384),
                );
                ui.horizontal(|ui| {
                    if ui.button("Example").clicked() {
                        self.draft = EXAMPLE.into();
                    }
                    if ui.button("Revert").clicked() {
                        self.draft = self.saved.clone();
                    }
                    if ui.button("Apply & restart").clicked() {
                        match Runtime::new(&self.draft) {
                            Ok(_) => {
                                self.saved = self.draft.clone();
                                self.enabled = true;
                                self.error.clear();
                                restart = true;
                            }
                            Err(e) => {
                                self.error = format!(
                                    "Draft rejected. {}",
                                    e.to_string().chars().take(180).collect::<String>()
                                )
                            }
                        }
                    }
                    if ui.button("Remove").clicked() {
                        *self = Self::default();
                        restart = true;
                    }
                });
                if self.draft != self.saved {
                    ui.colored_label(GOLD, "Only applied code is saved.");
                }
                ui.label(&self.error);
            });
        self.open = open;
        restart
    }
    pub fn controls(&mut self, ui: &mut egui::Ui, player: bool) {
        if !player && ui.button("Lua rules").clicked() {
            self.open = true;
        }
        if !self.saved.is_empty() {
            if self.enabled {
                ui.colored_label(GOLD, format!("{} pts", self.score));
            } else {
                ui.weak("Rules inactive");
            }
        }
        if !self.error.is_empty() {
            ui.colored_label(GOLD, &self.error);
        }
    }
    pub fn editing(&self) -> bool {
        self.open
    }
}
#[test]
fn rules_budget_and_fallback() {
    assert!(Runtime::new("while true do end").is_err());
    let mut rules = Rules::default();
    rules.load("return function() return os.time() end".into(), true);
    assert_eq!(
        rules.event("update", 0., DT, Vec2::ZERO, 1),
        Action::default()
    );
    assert!(!rules.error.is_empty());
}
#[test]
fn saved_script_requires_editor_activation() {
    let mut r = Rules::default();
    r.load(EXAMPLE.into(), false);
    r.event("collect", 0., 0., Vec2::ZERO, 2);
    assert_eq!(r.score, 0);
    r.load(EXAMPLE.into(), true);
    r.event("collect", 0., 0., Vec2::ZERO, 2);
    r.event("collect", 0., 0., Vec2::ZERO, 1);
    assert_eq!(r.score, 75);
    assert!(r.event("update", 0., DT, Vec2::ZERO, 1).speed > 4.5);
    r.restart();
    assert_eq!(r.score, 0);
}
