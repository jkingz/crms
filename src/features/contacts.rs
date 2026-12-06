//! Contacts: people at the Companies (see GLOSSARY.md). The demo builds 1 to 3 per built-in
//! Company from fixed name lists.

use std::sync::OnceLock;

use crate::features::companies::{COMPANIES, Company, Segment, Tag};

pub struct Contact {
    pub name: String,
    pub title: &'static str,
    pub company: &'static Company,
    pub email: String,
    pub phone: String,
}

const FIRST: [&str; 12] = [
    "Ava", "Ben", "Chen", "Dana", "Eli", "Farah", "Gus", "Hana", "Ivan", "Jade", "Kofi", "Lea",
];
const LAST: [&str; 10] = [
    "Ortiz", "Patel", "Quinn", "Rossi", "Sato", "Turner", "Usman", "Vega", "Weber", "Young",
];
const TITLES: [&str; 6] = [
    "VP Sales",
    "Head of Procurement",
    "CTO",
    "Operations Manager",
    "Finance Director",
    "IT Security Lead",
];

// shortcut: Companies added with the New Company form have no Contacts; add a Contacts table
// when Contacts can be created.
/// Every Contact, in the built-in Companies' order.
pub fn contacts() -> &'static [Contact] {
    static CONTACTS: OnceLock<Vec<Contact>> = OnceLock::new();
    CONTACTS.get_or_init(|| {
        let mut out = Vec::new();
        let mut n = 0;
        for (ci, c) in COMPANIES.iter().enumerate() {
            for _ in 0..=ci % 3 {
                let (first, last) = (FIRST[n % FIRST.len()], LAST[(n * 7) % LAST.len()]);
                out.push(Contact {
                    name: format!("{first} {last}"),
                    title: TITLES[n % TITLES.len()],
                    company: c,
                    email: format!(
                        "{}.{}@{}.com",
                        first.to_lowercase(),
                        last.to_lowercase(),
                        c.id
                    ),
                    phone: format!(
                        "+1 (415) {:03}-{:04}",
                        200 + n * 13 % 700,
                        1000 + n * 389 % 9000
                    ),
                });
                n += 1;
            }
        }
        out
    })
}

/// The Contacts the page shows: `None` is every Owner (the Company's) or Segment.
pub fn filter_contacts(owner: Option<&str>, segment: Option<Segment>) -> Vec<&'static Contact> {
    contacts()
        .iter()
        .filter(|c| owner.is_none_or(|o| c.company.owner == o))
        .filter(|c| segment.is_none_or(|s| c.company.tags.contains(&Tag::Segment(s))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_to_three_contacts_per_company_with_unique_emails() {
        for c in COMPANIES.iter() {
            let n = contacts().iter().filter(|x| x.company.id == c.id).count();
            assert!((1..=3).contains(&n), "{}: {n}", c.id);
        }
        let mut emails: Vec<_> = contacts().iter().map(|c| c.email.as_str()).collect();
        let total = emails.len();
        emails.sort_unstable();
        emails.dedup();
        assert_eq!(emails.len(), total);
    }

    #[test]
    fn filters_by_owner_and_segment() {
        assert_eq!(filter_contacts(None, None).len(), contacts().len());
        let noah = filter_contacts(Some("Noah Lee"), None);
        assert!(!noah.is_empty() && noah.iter().all(|c| c.company.owner == "Noah Lee"));
        let smb = filter_contacts(None, Some(Segment::Smb));
        assert!(!smb.is_empty());
        assert!(
            smb.iter()
                .all(|c| c.company.tags.contains(&Tag::Segment(Segment::Smb)))
        );
        assert!(filter_contacts(Some("Nobody"), None).is_empty());
    }
}
