use laravel::model::create;
use laravel::prelude::*;

use crate::diff;
use crate::models::ViewedFile;

#[laravel::input(fills = ViewedFile)]
#[validate(anyone)]
pub struct NewViewedFile {
    #[validate(required, max_length(1000))]
    path: String,
    #[validate(required, max_length(64))]
    sha: String,
}

pub async fn store(
    Params((owner, repo, number)): Params<(String, String, u64)>,
    Valid(input): Valid<NewViewedFile>,
) -> laravel::Result<Redirect> {
    if !diff::is_name(&owner) || !diff::is_name(&repo) {
        laravel::abort!(404);
    }

    let repository = format!("{owner}/{repo}");

    // Viewing it again replaces the earlier mark, which may be for older contents...
    ViewedFile::query()
        .filter(
            ViewedFile::repository.eq(&repository) & ViewedFile::number.eq(number) & ViewedFile::path.eq(&input.path),
        )
        .delete()
        .await?;
    create!(ViewedFile {
        repository,
        number,
        ..input
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(viewed_file: ViewedFile) -> laravel::Result<Redirect> {
    viewed_file.delete().await?;

    Ok(Redirect::back())
}
