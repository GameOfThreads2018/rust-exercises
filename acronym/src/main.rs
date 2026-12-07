// Write a function `acronym` that turns a phrase into an acronym.
// Example:
//          "HyperText Markup Language" -> HTML
//          "Something - I made up" -> "SIMU"
//          "GNU Image Manipulation Program" -> "GIMP"

pub fn acronym(phrase: &str) -> String {
    let mut result_string = String::new();
    let idx_string = phrase.split(' ');
    for word in idx_string {
        let idx_word = word.trim_start_matches(|c: char| !c.is_alphabetic());
        let all_caps = !word.is_empty() && word.chars().all(|c| !c.is_ascii_lowercase());
        let contains_more_uppercase =
            !word.is_empty() && word.chars().filter(|c| c.is_ascii_uppercase()).count() > 1;
        if word.contains('-') {
            let subword_idx = word.split('-');
            for subword in subword_idx {
                if let Some(first_char) = subword.chars().nth(0) {
                    result_string.push(first_char.to_ascii_uppercase());
                }
            }
        } else if all_caps {
            if let Some(first_char) = word.chars().nth(0) {
                result_string.push(first_char.to_ascii_uppercase());
            }
        } else if contains_more_uppercase {
            // push the first letter of the word
            if let Some(first_char) = word.chars().nth(0) {
                result_string.push(first_char.to_ascii_uppercase());
            }
            let other_ch = word.chars().skip(1).find(|c| c.is_uppercase());
            match other_ch {
                Some(c) => result_string.push(c),
                None => println!("Error, no other upper case char detected"),
            }
        } else {
            // push the first letter of the word
            if let Some(first_char) = idx_word.chars().nth(0) {
                result_string.push(first_char.to_ascii_uppercase());
            }
        }
    }
    return result_string;
}

fn main() {
    println!("{}", acronym("GNU Image Manipulation Program"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_cases() {
        assert_eq!(acronym(""), "");
        assert_eq!(acronym("Portable Network Graphics"), "PNG");
        assert_eq!(acronym("HyperText Markup Language"), "HTML");
        assert_eq!(acronym("Ruby on Rails"), "ROR");
        assert_eq!(acronym("First In, First Out"), "FIFO");
        assert_eq!(acronym("GNU Image Manipulation Program"), "GIMP");
        assert_eq!(acronym("PHP: Hypertext Preprocessor"), "PHP");
        assert_eq!(acronym("Complementary metal-oxide semiconductor"), "CMOS");
        assert_eq!(
            acronym("Rolling On The Floor Laughing So Hard That My Dogs Came Over And Licked Me"),
            "ROTFLSHTMDCOALM"
        );
        assert_eq!(acronym("Something - I made up from thin air"), "SIMUFTA");
        assert_eq!(acronym("The Road _Not_ Taken"), "TRNT");
        assert_eq!(acronym("Halley's Comet"), "HC");
    }
}
