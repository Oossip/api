const  comment_extracts = async () => {
  // Utility: sleep for N seconds
  const sleep = (seconds) => {
    return new Promise(resolve => setTimeout(resolve, seconds * 1000));
  };
  
  // Grab all top-level comment renderers
  const topLevelCommentRenderers = Array.from(
    document.querySelectorAll('ytd-comments ytd-comment-thread-renderer')
  ).filter(a => !a.closest('ytd-comment-replies-renderer'));
  
  
  // Grab all "more replies" buttons
  const moreRepliesButtons = document.querySelectorAll(
    "ytd-button-renderer#more-replies-sub-thread"
  );
  
  const pageComments = [];
  
  // Click all "load more replies" buttons
  Array.from(moreRepliesButtons).slice(0, 10).forEach(btn => btn.click());
  
  // Wait 5 seconds for replies to load
  await sleep(10);
  
  const processText = (rawText) => {
    if (!rawText) {
        return { text: "", likes: 0 };
    }
    
    // 🔹 Normalize newlines: collapse 2+ \n into a single \n
    const cleanedText = rawText.replace(/\n{2,}/g, "\n").trim();
    
    const parts = cleanedText.trim().split("\n");
    
      // We expect at least: [...textLines, number, trailingText]
      if (parts.length < 3) {
        return {
          text: rawText.trim(),
          likes: 0
        };
      }
    
      const trailingText = parts.pop();      // {text}
      const numberCandidate = parts.pop();   // {number}
    
      // Check if the extracted value is really a number
      const number = /^\d+$/.test(numberCandidate)
        ? Number(numberCandidate)
        : null;
    
      // Rebuild the main comment text
      const text = parts.join("\n").trim();
    
      return { text, likes: number ?? 0 };
  };
  
  // Process comments
  Array.from(topLevelCommentRenderers).slice(0, 20).forEach((topCommentRenderer, topCommentIndex) => {
    // Store top-level comment
    let pText = processText(topCommentRenderer.innerText);
    pageComments.push(`${topCommentIndex}#${null}#${pText.likes}#${pText.text}`);
  
    // Find replies inside this specific comment thread
    const replyRenderers = topCommentRenderer.querySelectorAll(
      "ytd-comment-replies-renderer ytd-comment-thread-renderer"
    );
    console.log(replyRenderers);
  
    Array.from(replyRenderers).slice(0, 2).forEach((replyRenderer, replyIndex) => {
      let pText = processText(replyRenderer.innerText);
      
      pageComments.push(`${replyIndex}#${topCommentIndex}#${pText.likes}#${pText.text}`);
    });
  });
  
  return pageComments;
};

// The web driver use the following callback to get the callback
const callback = arguments[arguments.length - 1];
(async () => {
    try {
        const strings = await comment_extracts();
        callback(strings);
    } catch (error) {
        callback(`${error}`);
    }
})();