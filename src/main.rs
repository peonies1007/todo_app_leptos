use leptos::prelude::*;

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (task, task_writer) = signal(Item::default());

    let (tasks, tasks_writer) = signal(Vec::<Item>::new());

    let (counter, counter_writer) = signal(0u32);
    view! {
        <main>
            <div>
                <div>"List of items :"</div>
                <div>
                    <For
                        each=move || tasks.get()
                        key=|task| task.id
                        children=move |task| {
                            view! {
                                <div>{task.title}</div>
                                <div>{task.description}</div>
                            }
                        }
                    />
                </div>
                <input
                    type="text"
                    placeholder="Type task..."
                    on:input=move |e| { task_writer.write().title = event_target_value(&e) }
                />
                <input
                    type="text"
                    placeholder="Type Description"
                    on:input=move |e| { task_writer.write().description = event_target_value(&e) }
                />
                <button on:click=move |_| {
                    counter_writer.set(counter.get() + 1);
                    tasks_writer
                        .write()
                        .push(Item {
                            id: counter.get(),
                            title: task.get().title,
                            description: task.get().description,
                        });
                }>"Add Item"</button>
            </div>
        </main>
    }
}

#[derive(Clone, Default)]
struct Item {
    id: u32,
    title: String,
    description: String,
}
