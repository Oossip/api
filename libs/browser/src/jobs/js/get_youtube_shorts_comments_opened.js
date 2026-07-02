// Function to check if an element is in the viewport
function isInViewport(element) {
    const rect = element.getBoundingClientRect();
    return (
        rect.top >= 0 &&
        rect.left >= 0 &&
        rect.bottom <= (window.innerHeight || document.documentElement.clientHeight) &&
        rect.right <= (window.innerWidth || document.documentElement.clientWidth)
    );
}

// Get all elements with user feedbacks class
// Those help the user to like dislike comment or share, etc...
var elements = document.querySelectorAll('button-view-model yt-touch-feedback-shape .yt-spec-touch-feedback-shape__fill');

// Filter only elements that are visible in the viewport
var visibleElements = Array.from(elements).filter(isInViewport);
if (visibleElements.length > 3) {
    // The thirs button is supposed to be the open comments button
    visibleElements[2].click();M
}
