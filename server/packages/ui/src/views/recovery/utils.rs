use dioxus::prelude::*;

use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct ClipboardCopier {
    pub copied_field: Signal<Option<(usize, &'static str)>>,
}

impl ClipboardCopier {
    pub fn copy(&mut self, text: String, idx: usize, field: &'static str) {
        let eval_instance = document::eval(&format!(
            "navigator.clipboard.writeText({:?});",
            text
        ));
        self.copied_field.set(Some((idx, field)));
        let mut sig = self.copied_field;
        spawn(async move {
            let _ = eval_instance.await;
            crate::sleep(std::time::Duration::from_secs(2)).await;
            if sig() == Some((idx, field)) {
                sig.set(None);
            }
        });
    }
}

pub fn use_clipboard() -> ClipboardCopier {
    let copied_field = use_signal(|| None::<(usize, &'static str)>);
    ClipboardCopier { copied_field }
}
