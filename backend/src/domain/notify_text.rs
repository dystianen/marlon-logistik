//! Indonesian copy for notifications.

use crate::{
    domain::{notifications::NewNotification, orders::OrderView, users::User},
    util::format_rupiah,
};

/// How a user is named in a notification: their name, else their email.
pub fn actor_name(u: &User) -> String {
    u.name.clone().unwrap_or_else(|| u.email.clone())
}

pub fn order_created(actor: &User, o: &OrderView) -> NewNotification {
    NewNotification {
        kind: "activity",
        dedupe_key: None,
        title: format!("DO baru {}", o.number),
        body: format!(
            "{} membuat DO untuk {} · {}",
            actor_name(actor),
            o.customer.name,
            o.vehicle.plate
        ),
        url: format!("/orders/{}", o.id),
    }
}

pub fn receipt_created(actor: &User, o: &OrderView, receiver: &str) -> NewNotification {
    NewNotification {
        kind: "activity",
        dedupe_key: None,
        title: format!("Penerimaan {}", o.number),
        body: format!(
            "{} mencatat penerimaan dari {}",
            actor_name(actor),
            receiver
        ),
        url: format!("/orders/{}", o.id),
    }
}

pub fn shortage(o: &OrderView, receipt_id: i64, short_items: usize) -> NewNotification {
    NewNotification {
        kind: "shortage",
        dedupe_key: Some(format!("shortage:{receipt_id}")),
        title: format!("Selisih barang {}", o.number),
        body: format!("{short_items} barang kurang dari yang dikirim"),
        url: format!("/orders/{}", o.id),
    }
}

pub fn payment_created(actor: &User, o: &OrderView, amount: i64) -> NewNotification {
    NewNotification {
        kind: "activity",
        dedupe_key: None,
        title: format!("Pembayaran {}", o.number),
        body: format!(
            "{} mencatat {} dari {}",
            actor_name(actor),
            format_rupiah(amount),
            o.customer.name
        ),
        url: format!("/orders/{}", o.id),
    }
}
