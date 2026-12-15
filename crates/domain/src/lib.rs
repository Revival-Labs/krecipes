// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod catalogue;
pub mod conversions;
pub mod identity;
pub mod measurement;
pub mod properties;
pub mod quantity;
pub mod ratings;
pub mod recipe;

/// Stable product identity for the Modern desktop line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductIdentity {
    pub name: &'static str,
    pub release_line: &'static str,
}

/// Returns the product identity without introducing UI or persistence dependencies.
pub const fn product_identity() -> ProductIdentity {
    ProductIdentity {
        name: "KRecipes Modern",
        release_line: "0.x",
    }
}

#[cfg(test)]
mod tests {
    use super::product_identity;

    #[test]
    fn identity_is_the_modern_product_line() {
        let identity = product_identity();
        assert_eq!(identity.name, "KRecipes Modern");
        assert_eq!(identity.release_line, "0.x");
    }
}
