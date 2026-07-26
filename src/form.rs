use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    router::{Form, page},
    view::view,
};

use crate::layout::source_view;

const SOURCE: &str = include_str!("form.rs");

#[derive(Deserialize, Serialize, Default)]
struct ContactForm {
    #[serde(default)]
    name: String,
    #[serde(default)]
    email: String,
}

struct ValidationErrors {
    name: Option<&'static str>,
    email: Option<&'static str>,
}

impl ValidationErrors {
    fn is_valid(&self) -> bool {
        self.name.is_none() && self.email.is_none()
    }
}

fn validate(form: &ContactForm) -> ValidationErrors {
    ValidationErrors {
        name: if form.name.trim().is_empty() {
            Some("名前を入力してください")
        } else {
            None
        },
        email: if !form.email.contains('@') {
            Some("有効なメールアドレスを入力してください")
        } else {
            None
        },
    }
}

// Next.js の Server Actions やクライアント側バリデーションライブラリ
// (zod 等)に相当する仕組みは無いため、`Form<T>` で受け取った値を自分で
// 検証する。GET でクエリ文字列に送るので、送信結果もブラウザの戻る/
// 進むやブックマークで再現できる。
#[page("/form")]
async fn form_page(form: Option<Form<ContactForm>>) -> Result {
    let (data, errors, submitted) = match form {
        Some(Form(data)) => {
            let errors = validate(&data);
            (data, errors, true)
        }
        None => (
            ContactForm::default(),
            ValidationErrors { name: None, email: None },
            false,
        ),
    };

    view! {
        <div class="hero">
            <h1>"お問い合わせフォーム"</h1>
            <form method="GET" action="/form" class="contact-form">
                <label>
                    "名前"
                    <input type="text" name="name" value=(data.name.as_str())>
                </label>
                if errors.name.is_some() {
                    <p class="error">(errors.name.unwrap())</p>
                }
                <label>
                    "メール"
                    <input type="text" name="email" value=(data.email.as_str())>
                </label>
                if errors.email.is_some() {
                    <p class="error">(errors.email.unwrap())</p>
                }
                <button type="submit">"送信"</button>
            </form>
            if submitted && errors.is_valid() {
                <p class="success">"受け付けました: " (data.name) " <" (data.email) ">"</p>
            }
        </div>
        source_view(source: SOURCE)
    }
}
