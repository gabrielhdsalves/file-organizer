/// Critério principal utilizado para agrupar e organizar os arquivos.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum OrganizationCriteria {
    #[default]
    FileType,
    ModifiedDate,
    Extension,
    Custom,
}

/// Opções adicionais que controlam o comportamento da organização.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdditionalOptions {
    pub group_by_category: bool,
    pub create_subfolders: bool,
    pub ignore_under_10kb: bool,
    pub move_instead_of_copy: bool,
}

impl Default for AdditionalOptions {
    fn default() -> Self {
        Self {
            group_by_category: true,
            create_subfolders: true,
            ignore_under_10kb: true,
            move_instead_of_copy: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_criteria_is_file_type() {
        assert_eq!(
            OrganizationCriteria::default(),
            OrganizationCriteria::FileType
        );
    }

    #[test]
    fn default_additional_options_match_safe_copy_preset() {
        let opts = AdditionalOptions::default();
        assert!(opts.group_by_category);
        assert!(opts.create_subfolders);
        assert!(opts.ignore_under_10kb);
        assert!(!opts.move_instead_of_copy);
    }
}
