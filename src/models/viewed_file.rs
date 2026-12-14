use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A file of a pull request the user has marked viewed, as it was then: a change to it since makes it unviewed again.
#[model]
pub struct ViewedFile {
    pub id: u64,
    pub repository: String,
    pub number: u64,
    pub path: String,
    /// GitHub's hash of the file's contents when it was viewed.
    pub sha: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ViewedFile)]
pub struct ViewedFileFactory;

impl ViewedFileFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ViewedFile> {
        create!(ViewedFile {
            repository: "techenby/ynava",
            number: 1_u64,
            path: "src/app.rs",
            sha: "blob",
        })
    }
}
