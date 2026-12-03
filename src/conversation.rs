use crate::finance::{assumptions, usd};
use crate::icons::Icon;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

struct Topic {
    title: &'static str,
    description: &'static str,
    icon: &'static str,
    section: &'static str,
    section_label: &'static str,
}

const TOPICS: [Topic; 3] = [
    Topic {
        title: "Capital and runway",
        description: "The spending cap, reserves and the first release of funds.",
        icon: "wallet",
        section: "#/capital-plan",
        section_label: "Review the capital plan",
    },
    Topic {
        title: "Miami pilot evidence",
        description: "The first 90 days and the case for funding a second market.",
        icon: "pin",
        section: "#/miami-pilot",
        section_label: "Review the Miami pilot",
    },
    Topic {
        title: "Merchant economics",
        description: "Free listings, paid placements and the website package.",
        icon: "store",
        section: "#/economics",
        section_label: "Review the economics",
    },
];

#[derive(Clone, PartialEq)]
struct Draft {
    subject: String,
    message: String,
}

impl Draft {
    fn as_text(&self) -> String {
        format!("{}\n\n{}", self.subject.trim(), self.message.trim())
    }

    fn as_email(&self, recipient: &str) -> String {
        let encode = |s: &str| String::from(web_sys::js_sys::encode_uri_component(s));
        let message = self
            .message
            .trim()
            .replace("\r\n", "\n")
            .replace('\n', "\r\n");
        format!(
            "mailto:{recipient}?subject={}&body={}",
            encode(self.subject.trim()),
            encode(&message)
        )
    }

    fn ready(&self) -> bool {
        !self.subject.trim().is_empty() && !self.message.trim().is_empty()
    }
}

fn initial_drafts() -> [Draft; 3] {
    let model = assumptions();
    let intro = crate::referral::invitation_url();
    let questions = [
        format!("I’d like to discuss the {} investment cap. Could we walk through the first 90 days of spending, the reserve and what would justify releasing the next portion of capital?", usd(model.investment_cap)),
        "I’d like to discuss the Miami plumbing pilot. Could we review the day-90 targets for verified listings, attributed inquiries and merchant responses, and how you’ll evaluate renewals among paying merchants?".to_owned(),
        format!("I’d like to discuss the merchant offer. During the first {} months of free listings, how will you measure demand for sponsored placements and the separate {} monthly website and marketing package?", model.free_listing_months, usd(model.website_package_price)),
    ];
    std::array::from_fn(|i| Draft {
        subject: format!("Relevant Search Directory — {}", TOPICS[i].title),
        message: format!(
            "Hello,\n\n{}\n\nWould you be available for a conversation?\n\nInvestor overview\n{intro}",
            questions[i]
        ),
    })
}

#[derive(Clone, Default)]
enum Feedback {
    #[default]
    Idle,
    Copied,
    Manual(String),
    Email,
    EmailFailed,
}

#[component]
pub fn InvestorConversation() -> impl IntoView {
    let selected = RwSignal::new(0usize);
    let drafts = RwSignal::new(initial_drafts());
    let draft = Memo::new(move |_| drafts.with(|items| items[selected.get()].clone()));
    let feedback = RwSignal::new(Feedback::Idle);
    let recipient = crate::sections::configured_recipient().unwrap_or_default();
    let email_hint = if recipient.is_empty() {
        "Copy this note into a reply to the person who shared the atlas, or choose the recipient in your email app.".to_owned()
    } else {
        format!("Your email app will open a draft to {recipient} for you to review.")
    };

    let copy = move |_| {
        let current = draft.get_untracked();
        let text = current.as_text();
        wasm_bindgen_futures::spawn_local(async move {
            let copied = crate::copy_url(&text).await;
            if draft.try_get_untracked().as_ref() != Some(&current) {
                return;
            }
            if copied {
                feedback.set(Feedback::Copied);
            } else {
                feedback.set(Feedback::Manual(text));
                request_animation_frame(|| {
                    if let Some(field) = document()
                        .get_element_by_id("conversation-copy-text")
                        .and_then(|element| element.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                    {
                        let _ = field.focus();
                        field.select();
                    }
                });
            }
        });
    };
    let email = move |_| {
        let current = draft.get_untracked();
        if window()
            .location()
            .set_href(&current.as_email(&recipient))
            .is_ok()
        {
            feedback.set(Feedback::Email);
        } else {
            feedback.set(Feedback::EmailFailed);
        }
    };

    view! {
        <article class="conversation-page" aria-labelledby="conversation-title">
            <header class="conversation-intro">
                <span class="conversation-eyebrow"><Icon name="team"/>"Investor follow-up"</span>
                <h1 id="conversation-title">"Start a founder conversation"</h1>
                <p>"Choose a topic and personalize a short introduction to the founder of Relevant Search Directory."</p>
            </header>
            <div class="conversation-workspace">
                <div class="conversation-agenda">
                    <fieldset class="conversation-topics">
                        <legend>"What would you like to discuss?"</legend>
                        {TOPICS.iter().enumerate().map(|(i,topic)|view!{
                            <label class="conversation-option" class:chosen=move || selected.get()==i>
                                <input type="radio" name="conversation-topic" value=i.to_string()
                                    aria-label=topic.title prop:checked=move || selected.get()==i
                                    on:change=move |_|{selected.set(i);feedback.set(Feedback::Idle);}/>
                                <span class="conversation-topic-mark"><Icon name=topic.icon/></span>
                                <span class="conversation-topic-copy"><strong>{topic.title}</strong><small>{topic.description}</small></span>
                                <span class="conversation-choice-dot" aria-hidden="true"></span>
                            </label>
                        }).collect_view()}
                    </fieldset>
                    <div class="conversation-reference">
                        <a href=move || TOPICS[selected.get()].section>{move || TOPICS[selected.get()].section_label}</a>
                        <a href="#/brief"><Icon name="book"/>"Investor brief"</a>
                    </div>
                </div>
                <section class="conversation-draft" aria-labelledby="draft-title">
                    <div class="conversation-draft-heading"><span class="conversation-draft-rule" aria-hidden="true"></span><h2 id="draft-title">"Your introduction"</h2></div>
                    <label class="conversation-field"><span>"Subject"</span>
                        <input type="text" maxlength="180" prop:value=move || draft.get().subject
                            on:input=move |ev|{let text=event_target_value(&ev);drafts.update(|items|items[selected.get_untracked()].subject=text);feedback.set(Feedback::Idle);}/>
                    </label>
                    <label class="conversation-field"><span>"Message"</span>
                        <textarea rows="9" maxlength="5000" prop:value=move || draft.get().message
                            on:input=move |ev|{let text=event_target_value(&ev);drafts.update(|items|items[selected.get_untracked()].message=text);feedback.set(Feedback::Idle);}></textarea>
                    </label>
                    <p class="conversation-hint">"Add a personal note if you wish. Each topic keeps its own draft while this page is open."</p>
                    <div class="conversation-actions">
                        <button type="button" class="conversation-email" disabled=move || !draft.get().ready() on:click=email>"Open email draft"<Icon name="arrow"/></button>
                        <button type="button" class="conversation-copy" disabled=move || !draft.get().ready() on:click=copy>
                            <Icon name="share"/>"Copy introduction"
                        </button>
                    </div>
                    <p class="conversation-recipient">{email_hint}</p>
                    <p aria-live="polite" class="conversation-feedback">{move||match feedback.get(){
                        Feedback::Idle => "",
                        Feedback::Copied => "Subject and message copied.",
                        Feedback::Manual(_) => "Select and copy the introduction below.",
                        Feedback::Email => "You can review and send the draft in your email app. If it didn’t open, use Copy introduction.",
                        Feedback::EmailFailed => "Use Copy introduction to move this draft into your email app.",
                    }}</p>
                    {move || if let Feedback::Manual(text)=feedback.get() {
                        Some(view!{<textarea id="conversation-copy-text" class="conversation-manual" rows="5"
                            aria-label="Introduction for manual copying" readonly prop:value=text></textarea>})
                    } else { None }}
                </section>
            </div>
        </article>
    }
}
