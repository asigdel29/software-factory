//! Validates a factory declaration against Open Factory Spec v0.2.0.
//!
//! It has the two layers of the spec: each file against its JSON Schema (copied to
//! factory/schemas/), then the cross-file rules of SPEC.md that a schema cannot express.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use include_dir::{Dir, include_dir};
use serde::Deserialize;
use serde_json::{Value, json};

/// The schemas of the spec. They are in the binary, so it can validate another repository.
static SCHEMAS: Dir = include_dir!("$CARGO_MANIFEST_DIR/factory/schemas");

/// The stage names that the spec keeps for itself.
const RESERVED: [&str; 3] = ["start", "end", "foreman"];

/// One stage of the blueprint, or the blueprint itself: the outer scope, which has no edge.
#[derive(Deserialize)]
struct Stage {
    /// The worker that does the stage.
    worker: String,
    /// The instructions. A string is the text, and a mapping names a file.
    prompt: Option<Value>,
    /// Where the stage continues.
    to: Option<Edges>,
    /// The first stage of a nested scope.
    start: Option<Start>,
    /// The stages of a nested scope.
    #[serde(default)]
    stages: BTreeMap<String, Stage>,
}

/// The entry of a scope.
#[derive(Deserialize)]
struct Start {
    /// The first stages.
    to: Edges,
}

/// One edge with no condition, or a list of edges with conditions.
#[derive(Deserialize)]
#[serde(untagged)]
enum Edges {
    /// The only next stage.
    One(String),
    /// The next stages, in order.
    Many(Vec<Edge>),
}

/// One edge of a list.
#[derive(Deserialize)]
struct Edge {
    /// The next stage.
    stage: String,
}

impl Edges {
    /// Returns the name of each next stage.
    fn targets(&self) -> Vec<&str> {
        match self {
            Edges::One(stage) => vec![stage],
            Edges::Many(edges) => edges.iter().map(|edge| edge.stage.as_str()).collect(),
        }
    }
}

/// The text of a file, with the path in the error.
fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| path.display().to_string())
}

/// Parses YAML. A duplicate key is an error, as SPEC.md section 3 requires.
fn yaml(text: &str, path: &Path) -> Result<Value> {
    serde_saphyr::from_str(text).with_context(|| path.display().to_string())
}

/// Returns the frontmatter and the body of a Markdown file.
fn frontmatter(path: &Path) -> Result<(Value, String)> {
    let text = read(path)?.replace("\r\n", "\n");
    let fences = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"));
    let (meta, body) =
        fences.with_context(|| format!("{}: no `---` frontmatter fences", path.display()))?;
    Ok((yaml(meta, path)?, body.to_string()))
}

/// Returns the sorted names in a folder. An absent folder has none.
fn names(dir: &Path) -> Result<Vec<String>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.retain(|name| !name.starts_with('.'));
    names.sort();
    Ok(names)
}

/// Returns the strings of a list field, or none when the field is absent or is not a list.
fn strings<'a>(value: &'a Value, key: &str) -> Vec<&'a str> {
    let list = value[key].as_array().into_iter().flatten();
    list.filter_map(Value::as_str).collect()
}

/// Returns the mappings of a list field.
fn items<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

/// One run of the validator: the tree, and what the checks collected from it.
struct Run {
    /// The folder of the declaration.
    root: PathBuf,
    /// The frontmatter of each worker.
    workers: BTreeMap<String, Value>,
    /// The name of each stage, in every scope.
    stages: BTreeSet<String>,
    /// Each error, in the order of the checks.
    errors: Vec<String>,
}

impl Run {
    /// Adds an error when `pass` is false.
    fn expect(&mut self, pass: bool, message: impl FnOnce() -> String) {
        if !pass {
            self.errors.push(message());
        }
    }

    /// Checks one document against a schema file. Returns true when it is valid.
    fn schema(&mut self, schema: &str, document: &Value, label: &str) -> Result<bool> {
        let mut registry = jsonschema::Registry::new();
        for file in SCHEMAS
            .files()
            .filter(|file| has_extension(file.path(), "json"))
        {
            let name = format!("factory:///{}", file.path().display());
            registry = registry.add(name, serde_json::from_slice::<Value>(file.contents())?)?;
        }
        let registry = registry.prepare()?;
        let validator = jsonschema::draft202012::options()
            .with_registry(&registry)
            .build(&json!({"$ref": format!("factory:///{schema}.schema.json")}))?;
        let before = self.errors.len();
        for error in validator.iter_errors(document) {
            let place = error.instance_path().to_string();
            self.errors.push(format!("{label}: {place}: {error}"));
        }
        Ok(self.errors.len() == before)
    }

    /// Reads the workers, and returns the name of the only foreman.
    fn workers(&mut self) -> Result<Option<String>> {
        for name in names(&self.root.join("workers"))? {
            let label = format!("workers/{name}/worker.md");
            let (meta, _) = frontmatter(&self.root.join(&label))?;
            self.schema("worker", &meta, &label)?;
            self.workers.insert(name, meta);
        }
        let is_foreman = |(_, meta): &(&String, &Value)| meta["workerRole"] == "foreman";
        let foremen: Vec<String> = self
            .workers
            .iter()
            .filter(is_foreman)
            .map(|(name, _)| name.clone())
            .collect();
        self.expect(foremen.len() == 1, || {
            format!("workers: exactly one foreman is required, found {foremen:?}")
        });
        Ok(foremen.into_iter().next())
    }

    /// Checks the blueprint: its foreman, its scopes and its stage names.
    fn blueprint(&mut self, blueprint: &Stage, foreman: &str) {
        self.expect(blueprint.worker == foreman, || {
            let worker = &blueprint.worker;
            format!("blueprint.worker `{worker}` is not the foreman")
        });
        self.scope(blueprint, "blueprint", foreman, &[]);
        let spawned: Vec<String> = self
            .workers
            .iter()
            .filter(|(_, meta)| meta.get("spawnableBy").is_some())
            .map(|(name, _)| format!("workers/{name}: spawnableBy is not allowed with a blueprint"))
            .collect();
        self.errors.extend(spawned);
        for name in RESERVED {
            self.expect(!self.stages.contains(name), || {
                format!("blueprint: reserved stage name `{name}`")
            });
        }
    }

    /// Checks one scope and its nested scopes. `owners` are the workers of the outer scopes.
    fn scope(&mut self, scope: &Stage, path: &str, foreman: &str, owners: &[&str]) {
        let starts = scope
            .start
            .as_ref()
            .map_or(Vec::new(), |start| start.to.targets());
        for start in &starts {
            self.expect(scope.stages.contains_key(*start), || {
                format!("{path}: start.to `{start}` is not a stage of this scope")
            });
        }
        for (name, stage) in &scope.stages {
            let label = format!("{path}/{name}");
            let is_new = self.stages.insert(name.clone());
            self.expect(is_new, || {
                format!("{path}: stage name `{name}` is not unique in the blueprint")
            });
            self.expect(owners.is_empty() || stage.worker != foreman, || {
                format!("{label}: the foreman is staffed inside a nested scope")
            });
            self.stage(stage, &label);
            for target in stage.to.iter().flat_map(Edges::targets) {
                let known = target == "end" || scope.stages.contains_key(target);
                self.expect(known, || {
                    format!("{label}: edge to `{target}`, which is not a sibling stage or end")
                });
            }
            if !stage.stages.is_empty() {
                self.expect(!owners.contains(&stage.worker.as_str()), || {
                    format!("{label}: worker containment is cyclic")
                });
                let owners = [owners, &[stage.worker.as_str()]].concat();
                self.scope(stage, &label, foreman, &owners);
            }
        }
        self.expect(reaches_end(scope, starts), || {
            format!("{path}: `end` is not reachable from start")
        });
    }

    /// Checks that the worker and the prompt file of one stage exist.
    fn stage(&mut self, stage: &Stage, label: &str) {
        let worker = &stage.worker;
        self.expect(self.workers.contains_key(worker), || {
            format!("{label}: worker `{worker}` has no workers/{worker}/worker.md")
        });
        let file = stage
            .prompt
            .as_ref()
            .and_then(|prompt| prompt["file"].as_str());
        if let Some(file) = file {
            self.expect(self.root.join(file).is_file(), || {
                format!("{label}: prompt file {file} does not exist")
            });
        }
    }

    /// Checks each automation: its schema, its prompt, and that its worker or stage exists.
    fn automations(&mut self) -> Result<()> {
        for slug in names(&self.root.join("automations"))? {
            let label = format!("automations/{slug}/automation.md");
            let (meta, body) = frontmatter(&self.root.join(&label))?;
            self.schema("automation", &meta, &label)?;
            self.expect(!body.trim().is_empty(), || {
                format!("{label}: the prompt body is empty")
            });
            self.known_worker(meta["worker"].as_str(), &label);
            self.known_stage(meta["stage"].as_str(), &label);
        }
        Ok(())
    }

    /// Adds an error when a document names a worker that does not exist.
    fn known_worker(&mut self, worker: Option<&str>, label: &str) {
        let known = worker.is_none_or(|worker| self.workers.contains_key(worker));
        self.expect(known, || {
            format!("{label}: unknown worker `{}`", worker.unwrap_or_default())
        });
    }

    /// Adds an error when a document names a stage that does not exist.
    fn known_stage(&mut self, stage: Option<&str>, label: &str) {
        let known = stage.is_none_or(|stage| self.stages.contains(stage));
        self.expect(known, || {
            format!("{label}: unknown stage `{}`", stage.unwrap_or_default())
        });
    }

    /// Checks each scorer: its schema, its rubric, its labels, and the workers and stages it names.
    fn scorers(&mut self) -> Result<()> {
        let mut seen = BTreeSet::new();
        for slug in names(&self.root.join("scorers"))? {
            let label = format!("scorers/{slug}/scorer.md");
            let (meta, body) = frontmatter(&self.root.join(&label))?;
            self.schema("scorer", &meta, &label)?;
            self.expect(!body.trim().is_empty(), || {
                format!("{label}: the rubric body is empty")
            });
            let name = meta["name"].to_string();
            let is_new = seen.insert(name.clone());
            self.expect(is_new, || {
                format!("{label}: scorer name {name} is not unique")
            });
            self.scorer_labels(&meta, &label);
            for worker in strings(&meta, "workers") {
                self.known_worker(Some(worker), &label);
            }
            for stage in strings(&meta, "stages") {
                self.known_stage(Some(stage), &label);
            }
        }
        Ok(())
    }

    /// Checks that the labels of a scorer are unique, and that a result can pass and can fail.
    fn scorer_labels(&mut self, meta: &Value, label: &str) {
        let values: Vec<String> = items(meta, "labels")
            .map(|entry| entry["value"].to_string())
            .collect();
        let unique: BTreeSet<&String> = values.iter().collect();
        self.expect(unique.len() == values.len(), || {
            format!("{label}: label values are not unique")
        });
        let passing = meta["passingScore"].as_f64().unwrap_or(0.0);
        let passes = |entry: &Value| {
            entry["score"]
                .as_f64()
                .is_some_and(|score| score >= passing)
        };
        let pass = items(meta, "labels").filter(|entry| passes(entry)).count();
        self.expect(pass > 0 && pass < values.len(), || {
            format!("{label}: labels need one score at or above passingScore and one below it")
        });
    }

    /// Checks each benchmark suite: its schema, its task list, and the workers and stage it names.
    fn benchmarks(&mut self) -> Result<()> {
        for slug in names(&self.root.join("benchmarks"))? {
            let label = format!("benchmarks/{slug}");
            let path = self.root.join(&label).join("suite.yaml");
            let suite = yaml(&read(&path)?, &path)?;
            self.schema("benchmark-suite", &suite, &format!("{label}/suite.yaml"))?;
            for config in items(&suite, "configurations") {
                for worker in items(config, "workers") {
                    self.known_worker(worker["worker"].as_str(), &label);
                }
            }
            self.known_stage(suite["stage"].as_str(), &label);
            self.tasks(&suite, &label)?;
        }
        Ok(())
    }

    /// Checks that the task list of a suite is equal to its task files, and checks each file.
    fn tasks(&mut self, suite: &Value, label: &str) -> Result<()> {
        let mut listed = strings(suite, "tasks");
        listed.sort_unstable();
        let mut files = names(&self.root.join(label).join("tasks"))?;
        files.retain(|name| has_extension(Path::new(name), "yaml"));
        let tasks: Vec<&str> = files
            .iter()
            .map(|name| name.trim_end_matches(".yaml"))
            .collect();
        self.expect(listed == tasks, || {
            format!("{label}: tasks list {listed:?} differs from task files {tasks:?}")
        });
        for file in &files {
            let task = format!("{label}/tasks/{file}");
            let path = self.root.join(&task);
            self.schema("benchmark-task", &yaml(&read(&path)?, &path)?, &task)?;
        }
        Ok(())
    }
}

/// Tells if a path has this file extension.
fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|found| found == extension)
}

/// Tells if a path of edges goes from the first stages to `end`.
fn reaches_end(scope: &Stage, starts: Vec<&str>) -> bool {
    let mut seen = BTreeSet::new();
    let mut todo = starts;
    while let Some(name) = todo.pop() {
        if name == "end" {
            return true;
        }
        if let Some(stage) = scope.stages.get(name)
            && seen.insert(name)
        {
            todo.extend(stage.to.iter().flat_map(Edges::targets));
        }
    }
    false
}

/// Returns each schema error and each cross-file error of the declaration in `root`.
pub(crate) fn validate(root: &Path) -> Result<Vec<String>> {
    let mut run = Run {
        root: root.to_path_buf(),
        workers: BTreeMap::new(),
        stages: BTreeSet::new(),
        errors: Vec::new(),
    };
    let path = root.join("factory.yaml");
    let factory = yaml(&read(&path)?, &path)?;
    let is_valid = run.schema("factory", &factory, "factory.yaml")?;
    let foreman = run.workers()?.unwrap_or_default();
    // The schema errors already explain a blueprint with a wrong shape.
    if is_valid && let Some(blueprint) = factory.get("blueprint") {
        run.blueprint(&Stage::deserialize(blueprint)?, &foreman);
    }
    run.automations()?;
    run.scorers()?;
    run.benchmarks()?;
    Ok(run.errors)
}

/// Validates the declaration in `root` and prints each error.
pub(crate) fn run(root: &str) -> Result<bool> {
    let errors = validate(Path::new(root))?;
    for error in &errors {
        eprintln!("{error}");
    }
    println!("factory: {} error(s)", errors.len());
    Ok(errors.is_empty())
}
