use appcore::common::{AppResult, error::app::AppError};
use thirtyfour::WebDriver;
use tokio::time::{Duration, sleep};

// [START] Function handler
/// Extracts Youtube Comments from a video
#[tracing::instrument(skip(web_driver))]
pub async fn grab_youtube_video_comments(
    web_driver: &WebDriver,
    url: &str,
) -> AppResult<Vec<String>> {
    // Save the original window
    let original_started_window = web_driver.window().await.map_err(|e| {
        tracing::error!("Web browser failed to obtain the original window: {}", e);
        AppError::Validation(format!(
            "Web browser failed to obtain the original window: {}",
            e
        ))
    })?;

    // Open a new tab.
    let tab_window_handle = web_driver.new_tab().await.map_err(|e| {
        tracing::error!("Web browser failed to new tab: {}", e);
        AppError::Validation(format!("Web browser failed to new tab: {}", e))
    })?;

    sleep(Duration::from_secs(2)).await;

    web_driver
        .switch_to_window(tab_window_handle)
        .await
        .map_err(|e| {
            tracing::error!("Web browser failed to switch to new tab: {}", e);
            AppError::Validation(format!("Web browser failed to switch to new tab: {}", e))
        })?;

    // Open the url
    web_driver.goto(url).await.map_err(|e| {
        tracing::error!("Web browser failed to load url: {}", e);
        AppError::Validation(format!("Web browser failed to load url: {}", e))
    })?;

    //Wait for page load
    web_driver
        .execute_async(
            r#"
            const callback = arguments[arguments.length - 1];
            if (document.readyState === 'complete') {
                callback(true);
            } else {
                window.addEventListener('load', () => callback(true));
            }
            "#,
            vec![],
        )
        .await
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to execute wait for page complete: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to execute wait for page complete: {}",
                e
            ))
        })?;

    sleep(Duration::from_secs(2)).await;

    // ---
    // Scroll to bottom
    web_driver
        .execute(
            r#"
            const scrollingElement = (document.scrollingElement || document.body);
            scrollingElement.scrollTop = scrollingElement.scrollHeight;
            "#,
            vec![],
        )
        .await
        .map_err(|e| {
            tracing::error!("Web browser failed to scroll to the bottom: {}", e);
            AppError::Validation(format!("Web browser failed to scroll to the bottom: {}", e))
        })?;

    // Wait after scroll
    sleep(Duration::from_secs(3)).await;

    // [START] ------------------- Processing function starts here
    let comments: Vec<String> = web_driver
        .execute_async(include_str!("js/get_youtube_comments.js"), vec![])
        .await
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to execute the asynchronous javascript: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to execute the asynchronous javascript: {}",
                e
            ))
        })?
        .convert()
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to convert the result to Vec<tring>: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to convert the result to Vec<tring>: {}",
                e
            ))
        })?;

    // [END] Extraction function ends here

    // CLose the new tab
    let _ = web_driver.close_window().await.map_err(|e| {
        tracing::error!(
            "Web browser failed to close the active tab (normaly): {}",
            e
        );
        AppError::Validation(format!(
            "Web browser failed to close the active tab (normaly): {}",
            e
        ))
    })?;
    web_driver
        .switch_to_window(original_started_window)
        .await
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to switch back to the original window: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to switch back to the original window: {}",
                e
            ))
        })?;

    Ok(comments)
}

/// Extracts Youtube COmments from a short video
#[tracing::instrument(skip(web_driver))]
pub async fn grab_youtube_short_comments(
    web_driver: &WebDriver,
    url: &str,
) -> AppResult<Vec<String>> {
    // Save the original window
    let original_started_window = web_driver.window().await.map_err(|e| {
        tracing::error!("Web browser failed to obtain the original window: {}", e);
        AppError::Validation(format!(
            "Web browser failed to obtain the original window: {}",
            e
        ))
    })?;

    // Open a new tab.
    let tab_window_handle = web_driver.new_tab().await.map_err(|e| {
        tracing::error!("Web browser failed to new tab: {}", e);
        AppError::Validation(format!("Web browser failed to new tab: {}", e))
    })?;

    web_driver
        .switch_to_window(tab_window_handle.clone())
        .await
        .map_err(|e| {
            tracing::error!("Web browser failed to switch to new tab: {}", e);
            AppError::Validation(format!("Web browser failed to switch to new tab: {}", e))
        })?;

    // Open the url
    web_driver.goto(url).await.map_err(|e| {
        tracing::error!("Web browser failed to load url: {}", e);
        AppError::Validation(format!("Web browser failed to load url: {}", e))
    })?;

    //Wait for page load
    web_driver
        .execute_async(
            r#"
            const callback = arguments[arguments.length - 1];
            if (document.readyState === 'complete') {
                callback(true);
            } else {
                window.addEventListener('load', () => callback(true));
            }
            "#,
            vec![],
        )
        .await
        .map_err(|e| {
            tracing::error!("Web browser failed to exec wait page complete: {}", e);
            AppError::Validation(format!(
                "Web browser failed to exec wait page complete: {}",
                e
            ))
        })?;

    sleep(Duration::from_secs(2)).await;

    // ---
    // We do not scroll here we open the comments panels at the right
    // of the short video
    web_driver
        .execute(
            include_str!("js/get_youtube_shorts_comments_opened.js"),
            vec![],
        )
        .await
        .map_err(|e| {
            tracing::error!("Web browser failed to scroll to the bottom: {}", e);
            AppError::Validation(format!("Web browser failed to scroll to the bottom: {}", e))
        })?;

    // Wait after scroll
    sleep(Duration::from_secs(5)).await;

    // [START] ------------------- Processing function starts here
    let comments: Vec<String> = web_driver
        .execute_async(include_str!("js/get_youtube_comments.js"), vec![])
        .await
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to execute the asynchronous javascript: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to execute the asynchronous javascript: {}",
                e
            ))
        })?
        .convert()
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to convert the result to Vec<tring>: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to convert the result to Vec<tring>: {}",
                e
            ))
        })?;

    // [END] Extraction function ends here

    // CLose the new tab
    // CLose the new tab
    let _ = web_driver.close_window().await.map_err(|e| {
        tracing::error!(
            "Web browser failed to close the active tab (normaly): {}",
            e
        );
        AppError::Validation(format!(
            "Web browser failed to close the active tab (normaly): {}",
            e
        ))
    })?;
    web_driver
        .switch_to_window(original_started_window)
        .await
        .map_err(|e| {
            tracing::error!(
                "Web browser failed to switch back to the original window: {}",
                e
            );
            AppError::Validation(format!(
                "Web browser failed to switch back to the original window: {}",
                e
            ))
        })?;

    Ok(comments)
}

// [END] Function handler
