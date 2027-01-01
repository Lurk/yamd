use std::fmt::Display;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::Image;

/// # Images
///
/// Two or more [Image]s, each on its own line. The block ends at the first line that is not an
/// image, and that line starts a new block. There is no 1:1 match for that in HTML.
///
/// Example:
///
/// ```text
/// ![alt](src)
/// ![alt](src)
/// ```
///
/// HTML equivalent:
///
/// ```html
/// <div class="images">
///     <img src="url" alt="alt"/>
///     <img src="url" alt="alt"/>
/// </div>
/// ```
///
/// # Round-trip invariant
///
/// A single-element `Images` has no grammatical form distinct from a lone
/// [`Image`] — both serialize to `![alt](src)`. Constructing
/// `Images::new(vec![image])` (with fewer than two images) is permitted for
/// now but will not round-trip (it will parse back as `Image`). A future
/// breaking change is expected to reject bodies shorter than two at
/// construction.

#[derive(Debug, PartialEq, Clone, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Images {
    pub body: Vec<Image>,
}

impl Images {
    pub fn new(body: Vec<Image>) -> Self {
        Self { body }
    }
}

impl Display for Images {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.body
                .iter()
                .map(|image| image.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::Image;

    #[test]
    fn images() {
        let images = Images::new(vec![Image::new("alt", "src"), Image::new("alt", "src")]);
        assert_eq!(images.to_string(), "![alt](src)\n![alt](src)");
    }
}
