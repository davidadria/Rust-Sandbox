use std::collections::*;

// esto es un trait, pronto lo explicare a detalle
#[derive(Debug)] // permite usar {:?}
struct Task {
    id: u32,
    title: String,
    priority: u8, // mayor num = mas prioridad
    category: String,
}

impl Task {
    fn new(id: u32, title: String, priority: u8, category: String) -> Self {
        Self {
            id,
            title,
            priority,
            category,
        }
    }
}

// esto es un trait, pronto lo explicare a detalle
#[derive(Debug)] // permite usar {:?}
struct TaskManager {
    history: Vec<Task>, // registro lineal de tareas
    pending_queue: VecDeque<Task>,
    tasks_by_id: HashMap<u32, Task>,
    tasks_by_category: BTreeMap<String, Vec<Task>>,
    unique_ids: BTreeSet<u32>,
}

impl TaskManager {
    fn new() -> Self {
        Self {
            history: Vec::new(),
            pending_queue: VecDeque::new(),
            tasks_by_id: HashMap::new(),
            tasks_by_category: BTreeMap::new(),
            unique_ids: BTreeSet::new(),
        }
    }

    // registrar tareas
    fn add_to_history(&mut self, task: Task) {
        self.history.push(task);
    }

    // devolver historial
    fn get_history(&self) -> &[Task] {
        &self.history
    }

    // añadir tareas al final de la cola
    fn enqueue_task(&mut self, task: Task) {
        self.pending_queue.push_back(task);
    }

    // sacar el primer valor
    fn dequeue_task(&mut self) -> Option<Task> {
        self.pending_queue.pop_front()
    }

    // vincular tareas a sus ids
    fn vincular_tarea_id(&mut self, task: Task) {
        self.tasks_by_id.insert(task.id, task);
    }

    // buscar en el mapa una tarea mediante id
    // devuelve una referencia a una tarea
    fn find_task_by_id(&self, id: u32) -> Option<&Task> {
        for (key, tarea) in self.tasks_by_id.iter() {
            if *key == id {
                return Some(&tarea);
            }
        }
        return None;
    }

    /* Forma optima, arriba es para practicar logica
     * self.tasks_by_id.get(&id)
     */

    // tengo que empezar a profundizar en programacion funcional
    fn insertar_tarea(&mut self, tarea: Task) {
        self.tasks_by_category
            .entry(tarea.category.clone()) // copiar la categoria ppara usarla como clave
            .or_default() // si no existe el vec de la cat
            .push(tarea); // añadir tarea
    }

    // lo mismo, tengo que ver programacion funcional el siguiente punto
    fn get_tasks_by_category(&self, category: &str) -> Vec<&Task> {
        match self.tasks_by_category.get(category) {
            Some(tarea) => tarea.iter().collect(),
            None => Vec::new(),
        }
    }

    fn insert_unique_id(&mut self, id: u32) {
        if self.unique_ids.contains(&id) {
            println!("El id {} ya existe, no sera insertado de nuevo", id);
        } else {
            self.unique_ids.insert(id);
            println!("ID {} insertado", id);
        }
    }
}

fn main() {
    println!("GESTOR DE TAREAS");
    let mut manejador = TaskManager::new();

    // paso 1
    manejo_vector(&mut manejador);

    // paso 2
    manejo_vec_deque(&mut manejador);

    // paso 3
    manejo_hash_map(&mut manejador);

    // paso 4
    manejo_btree_map(&mut manejador);

    // paso 5
    manejo_btree_set(&mut manejador);
}

fn manejo_vector(manejador: &mut TaskManager) -> &mut TaskManager {
    println!("\nManejador del Vector");
    let tarea1 = Task::new(1, "Tarea 1".to_string(), 0, "Vector".to_string());
    let tarea2 = Task::new(2, "Tarea 2".to_string(), 1, "Vector".to_string());
    let tarea3 = Task::new(3, "Tarea 3".to_string(), 0, "Vector".to_string());

    // insertar tareas
    manejador.add_to_history(tarea1);
    manejador.add_to_history(tarea2);
    manejador.add_to_history(tarea3);

    // ver tareas
    let historial_actual = manejador.get_history();
    for tarea in historial_actual {
        println!("{:?}", tarea);
    }

    manejador
}

fn manejo_vec_deque(manejador: &mut TaskManager) -> &mut TaskManager {
    println!("\nManejador del VecDeque");

    let tarea1 = Task::new(1, "Tarea 1".to_string(), 0, "Vector".to_string());
    let tarea2 = Task::new(2, "Tarea 2".to_string(), 1, "Vector".to_string());
    let tarea3 = Task::new(3, "Tarea 3".to_string(), 0, "Vector".to_string());

    // insertar tareas
    manejador.enqueue_task(tarea1);
    manejador.enqueue_task(tarea2);
    manejador.enqueue_task(tarea3);

    // sacar la primera tarea
    match manejador.dequeue_task() {
        Some(value) => {
            println!("{:?}", value);
        }
        None => {
            println!("Tarea no encontrada");
        }
    }

    manejador
}

fn manejo_hash_map(manejador: &mut TaskManager) -> &mut TaskManager {
    println!("\nMandejador del HashMap");

    let tarea1 = Task::new(1, "Tarea 1".to_string(), 0, "Vector".to_string());
    let tarea2 = Task::new(2, "Tarea 2".to_string(), 1, "Vector".to_string());
    let tarea3 = Task::new(3, "Tarea 3".to_string(), 0, "Vector".to_string());

    manejador.vincular_tarea_id(tarea1);
    manejador.vincular_tarea_id(tarea2);
    manejador.vincular_tarea_id(tarea3);

    match manejador.find_task_by_id(1) {
        Some(value) => {
            println!("{:?}", value);
        }
        None => {
            println!("Tarea no encontrada");
        }
    }

    manejador
}

fn manejo_btree_map(manejador: &mut TaskManager) -> &mut TaskManager {
    println!("\nManejador del BTreeMap");

    let tarea1 = Task::new(1, "Tarea 1".to_string(), 0, "Categoria 1".to_string());
    let tarea2 = Task::new(2, "Tarea 2".to_string(), 1, "Categoria 1".to_string());
    let tarea3 = Task::new(3, "Tarea 3".to_string(), 3, "Categoria 2".to_string());
    let tarea4 = Task::new(4, "Tarea 11".to_string(), 2, "Categoria 1".to_string());
    let tarea5 = Task::new(5, "Tarea 22".to_string(), 1, "Categoria 3".to_string());
    let tarea6 = Task::new(6, "Tarea 33".to_string(), 0, "Categoria 2".to_string());

    let vector_tareas = vec![tarea1, tarea2, tarea3, tarea4, tarea5, tarea6]; // ownership transferida

    for tarea in vector_tareas {
        manejador.insertar_tarea(tarea);
    }

    manejador.get_tasks_by_category("Categoria 1");

    manejador
}

fn manejo_btree_set(manejador: &mut TaskManager) -> &mut TaskManager {
    let id1 = 1; // bien
    let id2 = 2; // bien
    let id3 = 1; // repetido

    manejador.insert_unique_id(id1);
    manejador.insert_unique_id(id2);
    manejador.insert_unique_id(id3);

    manejador
}
