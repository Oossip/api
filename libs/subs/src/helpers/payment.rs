#[derive(Debug, PartialEq)]
pub enum PaymentReference<'a> {
    Subscription {
        subscription_id: &'a str,
    },

    /// Single payment
    SubscriptionOuter {
        subscription_id: &'a str,
        payment_id: &'a str,
    },
    Unknown,
}

pub struct PaymentHelper {}

impl PaymentHelper {
    pub fn build_subscription_reference_id(subscription_id: &str) -> String {
        format!("sub_pay_{}", subscription_id)
    }

    pub fn build_subscription_out_payment_reference_id(subscription_id: &str, payment_id: &str) -> String {
        format!("sub_pay_outer_{}_{}", subscription_id, payment_id)
    }

    pub fn parse_payment_reference(reference: &str) -> PaymentReference<'_> {
        // sub_pay_outer_{subscription_id}_{payment_id}
        if let Some(rest) = reference.strip_prefix("sub_pay_outer_") {
            let mut parts = rest.splitn(2, '_');
            if let (Some(subscription_id), Some(payment_id)) =
                (parts.next(), parts.next())
            {
                return PaymentReference::SubscriptionOuter {
                    subscription_id,
                    payment_id,
                };
            }
        }

        // sub_pay_{subscription_id}
        if let Some(subscription_id) = reference.strip_prefix("sub_pay_") {
            return PaymentReference::Subscription {
                subscription_id,
            };
        }

        PaymentReference::Unknown
    }
}