//! Word lists for generated test data. They were written by hand for this project and are
//! released under the project's MIT license; see testdata/NOTICE. City and company
//! names are assembled from generic words, so any match with a real place or business is
//! coincidence. Changing a list changes generated output, so treat edits as a breaking change.

/// Given names, drawn uniformly.
#[rustfmt::skip]
pub const FIRST_NAMES: [&str; 120] = [
    "Aaron", "Abigail", "Adam", "Adrian", "Aiden", "Alan", "Alice", "Alicia", "Amara", "Amelia",
    "Andre", "Andrea", "Angela", "Anna", "Anthony", "Aria", "Arthur", "Ava", "Benjamin",
    "Bianca", "Brandon", "Brian", "Caleb", "Camila", "Carlos", "Caroline", "Charles", "Chloe",
    "Christopher", "Claire", "Daniel", "David", "Deborah", "Diana", "Dmitri", "Dylan",
    "Eleanor", "Elena", "Elias", "Elijah", "Emily", "Emma", "Eric", "Esther", "Ethan", "Evelyn",
    "Felix", "Fiona", "Gabriel", "Grace", "Hana", "Hannah", "Harper", "Henry", "Hugo", "Ian",
    "Imani", "Isaac", "Isabel", "Ivy", "Jack", "Jacob", "James", "Jasmine", "Javier", "Jessica",
    "Joanna", "John", "Jordan", "Joseph", "Julia", "Julian", "Kai", "Karen", "Keisha", "Kevin",
    "Laura", "Layla", "Leah", "Leo", "Liam", "Lily", "Lucas", "Lucy", "Luis", "Madison",
    "Malik", "Maria", "Marcus", "Maya", "Mei", "Michael", "Mia", "Naomi", "Nathan", "Nina",
    "Noah", "Nora", "Olivia", "Omar", "Owen", "Paul", "Priya", "Rachel", "Rafael", "Rosa",
    "Ruby", "Ryan", "Samuel", "Sara", "Sofia", "Stella", "Thomas", "Tyler", "Valeria", "Victor",
    "Violet", "William", "Yusuf", "Zoe",
];

/// Family names, drawn uniformly.
#[rustfmt::skip]
pub const LAST_NAMES: [&str; 106] = [
    "Adams", "Ahmed", "Allen", "Alvarez", "Anderson", "Bailey", "Baker", "Bennett", "Brooks",
    "Brown", "Campbell", "Carter", "Castillo", "Chen", "Clark", "Collins", "Cook", "Cooper",
    "Cruz", "Davis", "Diaz", "Edwards", "Evans", "Fischer", "Flores", "Foster", "Garcia",
    "Gomez", "Gonzalez", "Gray", "Green", "Gupta", "Hall", "Harris", "Hayes", "Hernandez",
    "Hill", "Howard", "Hughes", "Jackson", "James", "Jenkins", "Johnson", "Jones", "Kelly",
    "Khan", "Kim", "King", "Kowalski", "Lee", "Lewis", "Lopez", "Martin", "Martinez", "Mendoza",
    "Miller", "Mitchell", "Moore", "Morales", "Morgan", "Murphy", "Nakamura", "Nelson",
    "Nguyen", "O'Connor", "Ortiz", "Park", "Parker", "Patel", "Perez", "Peterson", "Phillips",
    "Price", "Ramirez", "Reed", "Reyes", "Richardson", "Rivera", "Roberts", "Robinson",
    "Rodriguez", "Rogers", "Ross", "Russell", "Sanchez", "Scott", "Shah", "Silva", "Smith",
    "Stewart", "Sullivan", "Tanaka", "Taylor", "Thomas", "Thompson", "Torres", "Turner",
    "Walker", "Ward", "Watson", "White", "Williams", "Wilson", "Wood", "Wright", "Young",
];

/// Street names, combined with a suffix and a house number.
#[rustfmt::skip]
pub const STREET_NAMES: [&str; 68] = [
    "Maple", "Oak", "Cedar", "Pine", "Elm", "Birch", "Willow", "Aspen", "Spruce", "Walnut",
    "Chestnut", "Hickory", "Magnolia", "Laurel", "Juniper", "Sycamore", "Poplar", "Cypress",
    "Hawthorn", "Alder", "Meadow", "Lake", "River", "Brook", "Spring", "Hill", "Ridge",
    "Valley", "Forest", "Park", "Garden", "Orchard", "Prairie", "Harbor", "Bay", "Canyon",
    "Summit", "Highland", "Sunset", "Sunrise", "Mill", "Church", "School", "Market", "Union",
    "Liberty", "Franklin", "Lincoln", "Washington", "Jefferson", "Madison", "Jackson", "Grant",
    "Main", "Center", "High", "Front", "North", "South", "East", "West", "Railroad", "Bridge",
    "Quarry", "Fox", "Heron", "Robin", "Sparrow",
];

/// USPS-style street suffix abbreviations.
#[rustfmt::skip]
pub const STREET_SUFFIXES: [&str; 12] = [
    "St", "Ave", "Rd", "Blvd", "Ln", "Dr", "Ct", "Pl", "Way", "Ter", "Pkwy", "Cir",
];

/// First halves of generated city names.
#[rustfmt::skip]
pub const CITY_PREFIXES: [&str; 31] = [
    "Ash", "Bright", "Cedar", "Clear", "Copper", "Deer", "Eagle", "Elm", "Fair", "Fern", "Glen",
    "Gold", "Granite", "Green", "Hazel", "Iron", "Lake", "Maple", "Mill", "Oak", "Pine", "Red",
    "Rock", "Rose", "Silver", "Spring", "Stone", "Sun", "West", "Willow", "Wolf",
];

/// Second halves of generated city names, joined without a space.
#[rustfmt::skip]
pub const CITY_SUFFIXES: [&str; 16] = [
    "brook", "dale", "field", "ford", "haven", "hill", "hurst", "land", "mont", "port", "ridge",
    "ton", "vale", "view", "ville", "wood",
];

/// USPS two-letter codes for the 50 states and the District of Columbia.
#[rustfmt::skip]
pub const STATES: [&str; 51] = [
    "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "DC", "FL", "GA", "HI", "ID", "IL", "IN",
    "IA", "KS", "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH",
    "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN", "TX", "UT",
    "VT", "VA", "WA", "WV", "WI", "WY",
];

/// Brand-like words for company names.
#[rustfmt::skip]
pub const COMPANY_WORDS: [&str; 51] = [
    "Acorn", "Anchor", "Apex", "Arbor", "Atlas", "Beacon", "Birch", "Blue", "Bright", "Canyon",
    "Cedar", "Cobalt", "Compass", "Copper", "Crescent", "Crystal", "Delta", "Ember",
    "Evergreen", "Falcon", "Fern", "Granite", "Harbor", "Horizon", "Indigo", "Juniper",
    "Keystone", "Lantern", "Linden", "Lumen", "Maple", "Meridian", "Mesa", "Northstar", "Oak",
    "Orbit", "Pebble", "Pine", "Prairie", "Quartz", "Redwood", "Ridge", "River", "Sable",
    "Silver", "Spruce", "Summit", "Tidal", "Timber", "Vertex", "Willow",
];

/// Industry words for company names.
#[rustfmt::skip]
pub const COMPANY_INDUSTRIES: [&str; 22] = [
    "Analytics", "Bakery", "Builders", "Consulting", "Design", "Dynamics", "Energy", "Foods",
    "Freight", "Health", "Labs", "Logistics", "Media", "Outfitters", "Robotics", "Software",
    "Studios", "Supply", "Systems", "Textiles", "Tools", "Ventures",
];

/// Legal-form suffixes for company names.
#[rustfmt::skip]
pub const COMPANY_SUFFIXES: [&str; 6] = [
    "Inc.", "LLC", "Co.", "Group", "Partners", "Corp.",
];

/// Domains reserved for documentation by RFC 2606 and RFC 6761; mail to them never reaches anyone.
#[rustfmt::skip]
pub const EMAIL_DOMAINS: [&str; 3] = [
    "example.com", "example.org", "example.net",
];

#[cfg(test)]
mod tests {
    use crate::fnv1a;

    /// Each list's length and the FNV-1a hash of its items joined by `\n`, computed from
    /// `testdata/data.blood` at blood-test-data commit 54b55b44a588c432fc9523ecc805031ccec20f81.
    /// Generated output depends on every item and its position, so a changed, added,
    /// removed or reordered word fails this test.
    const BLOOD_LISTS: [(&str, &[&str], usize, u64); 11] = [
        ("FIRST_NAMES", &super::FIRST_NAMES, 120, 0x9B1CAE1133B020DF),
        ("LAST_NAMES", &super::LAST_NAMES, 106, 0xC901AE018066210D),
        ("STREET_NAMES", &super::STREET_NAMES, 68, 0x23B815EB4DC0802D),
        (
            "STREET_SUFFIXES",
            &super::STREET_SUFFIXES,
            12,
            0x5120D2B036941008,
        ),
        (
            "CITY_PREFIXES",
            &super::CITY_PREFIXES,
            31,
            0xF39C57826C0F69DC,
        ),
        (
            "CITY_SUFFIXES",
            &super::CITY_SUFFIXES,
            16,
            0xD7BE5A724D11041C,
        ),
        ("STATES", &super::STATES, 51, 0x21C788DDBD11D227),
        (
            "COMPANY_WORDS",
            &super::COMPANY_WORDS,
            51,
            0xC2840685F643CF0F,
        ),
        (
            "COMPANY_INDUSTRIES",
            &super::COMPANY_INDUSTRIES,
            22,
            0xAE82FCEC8801EEAE,
        ),
        (
            "COMPANY_SUFFIXES",
            &super::COMPANY_SUFFIXES,
            6,
            0x0DC306E01A98D928,
        ),
        (
            "EMAIL_DOMAINS",
            &super::EMAIL_DOMAINS,
            3,
            0x795B5938BE645943,
        ),
    ];

    #[test]
    fn word_lists_match_the_blood_data() {
        for (name, list, len, hash) in BLOOD_LISTS {
            assert_eq!(list.len(), len, "{name} length");
            assert_eq!(fnv1a(&list.join("\n")), hash, "{name} contents");
        }
    }
}
