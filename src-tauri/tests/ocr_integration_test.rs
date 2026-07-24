use std::path::Path;

use komik_ai_lib::ocr::OcrBackend;

/// Integration test for the OCR pipeline.
///
/// This test verifies that:
/// 1. TesseractBackend can be initialized
/// 2. It detects Tesseract as available when installed
/// 3. It can recognize text from a test image
/// 4. It returns reasonable results with confidence
///
/// Requires: Tesseract 5.x installed, TESSDATA_PREFIX set,
/// and test-images/ocr-test.png present.
#[tokio::test]
async fn test_tesseract_backend_recognizes_text() {
    // Check if Tesseract is available via the global cache
    let available = komik_ai_lib::ocr::tesseract::is_tesseract_available();
    if !available {
        println!("SKIP: Tesseract not available on this system");
        return;
    }

    // Load the test image
    let test_image_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("test-images")
        .join("ocr-test.png");

    if !test_image_path.exists() {
        println!("SKIP: Test image not found at {:?}", test_image_path);
        return;
    }

    let img = image::open(&test_image_path).expect("Failed to load test image");

    println!(
        "Test image loaded: {:?} ({}x{})",
        test_image_path,
        img.width(),
        img.height()
    );

    // Create TesseractBackend and run OCR
    let backend = komik_ai_lib::ocr::TesseractBackend::new();

    // Check backend info
    let info = backend.info();
    println!("Backend: {} v{}", info.name, info.version);
    println!("Available: {}", info.available);
    println!("Description: {}", info.description);

    assert!(info.available, "Tesseract should be available");
    assert_eq!(info.name, "TesseractOCR");

    // Run OCR
    let result = backend
        .recognize(&img)
        .await
        .expect("OCR recognition should succeed");

    // Verify results
    println!("\n=== OCR RESULTS ===");
    println!("Engine: {} v{}", result.engine, result.engine_version);
    println!("Processing time: {}ms", result.processing_time_ms);
    println!(
        "Average confidence: {:.2}%",
        result.average_confidence * 100.0
    );
    println!("Number of blocks: {}", result.blocks.len());

    for block in &result.blocks {
        println!(
            "  Block #{}: \"{}\" (conf={:.1}%)",
            block.block_index,
            block.text,
            block.confidence * 100.0
        );
    }

    // Verify we got some text
    assert!(
        !result.blocks.is_empty(),
        "Should have at least one text block"
    );
    assert!(
        result.average_confidence > 0.0,
        "Should have positive confidence"
    );

    // Verify we can find expected text
    let all_text: String = result
        .blocks
        .iter()
        .map(|b| b.text.clone())
        .collect::<Vec<_>>()
        .join(" ");

    // Check for Japanese characters (should contain "世界" or other expected text)
    let has_japanese = all_text.contains("世界") || all_text.contains("気象");
    let has_english = all_text.contains("Hello") || all_text.contains("OCR");

    println!("\n=== VERIFICATION ===");
    println!("Contains Japanese text: {}", has_japanese);
    println!("Contains English text: {}", has_english);
    println!("Full recognized text: {}", all_text);

    assert!(
        has_japanese || has_english,
        "Should recognize at least some text from the image. Got: {}",
        all_text
    );

    println!("\n✅ OCR INTEGRATION TEST PASSED!");
}
