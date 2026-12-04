use app::http::handlers::{clients, settings};
use app::models::Client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn every_page_has_a_rail_tile_for_each_client(app: Application) -> laravel::Result<()> {
    let acme = create!(Client {
        name: "Acme Health"
    })
    .await?;
    let side_projects = create!(Client {
        name: "Side projects"
    })
    .await?;

    app.get(route!(settings::show)?)
        .await
        .assert_ok()
        .assert_see(&format!(
            r#"href="{}" title="Acme Health">AH<"#,
            route!(clients::show, &acme)?
        ))
        .assert_see(&format!(
            r#"href="{}" title="Side projects">SP<"#,
            route!(clients::show, &side_projects)?
        ));

    Ok(())
}

#[laravel::test]
async fn the_rail_marks_the_client_being_viewed(app: Application) -> laravel::Result<()> {
    let acme = create!(Client {
        name: "Acme Health"
    })
    .await?;
    let northwind = create!(Client {
        name: "Northwind Studio"
    })
    .await?;

    app.get(route!(clients::show, &northwind)?)
        .await
        .assert_ok()
        .assert_see(&format!(
            r#"href="{}" title="Northwind Studio" aria-current="page">NS<"#,
            route!(clients::show, &northwind)?
        ))
        .assert_see(&format!(
            r#"href="{}" title="Acme Health">AH<"#,
            route!(clients::show, &acme)?
        ));

    Ok(())
}

#[laravel::test]
async fn client_initials_come_from_the_first_two_words(_app: Application) -> laravel::Result<()> {
    let initials = async |name: &str| -> laravel::Result<String> {
        Ok(create!(Client { name }).await?.rail_initials())
    };

    assert_eq!(initials("Acme Health").await?, "AH");
    assert_eq!(initials("side projects for fun").await?, "SP");
    assert_eq!(initials("TechEnby").await?, "TE");

    Ok(())
}

#[laravel::test]
async fn initials_chosen_in_settings_replace_the_made_up_ones(
    _app: Application,
) -> laravel::Result<()> {
    let client = create!(Client {
        name: "Acme Health",
        initials: "acm"
    })
    .await?;

    assert_eq!(client.rail_initials(), "ACM");

    Ok(())
}
