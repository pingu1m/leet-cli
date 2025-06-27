use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;
use std::process::Command;
use regex::Regex;
use url::Url;
use reqwest::blocking::Client;
use serde_json::Value;

#[derive(Parser)]
#[command(name = "leet")]
#[command(about = "CLI tool for running LeetCode solutions")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run LeetCode problems
    Run {
        /// LeetCode problem number
        number: String,

        /// Use Python solution
        #[arg(long, conflicts_with = "rust")]
        python: bool,

        /// Use Rust solution
        #[arg(long, conflicts_with = "python")]
        rust: bool,
    },
    /// Create new LeetCode problem from URL
    New {
        /// LeetCode problem URL
        url: String,
    },
    /// Debug: Print all information found from LeetCode API
    Debug {
        /// LeetCode problem URL
        url: String,
    },
}

#[derive(Debug)]
struct ProblemInfo {
    number: String,
    slug: String,
    title: String,
    function_name: String,
    parameters: String,
    return_type: String,
    examples: Vec<TestCase>,
}

#[derive(Debug)]
struct TestCase {
    input: String,
    output: String,
    explanation: Option<String>,
}

fn check_cargo_toml() -> Result<(), Box<dyn std::error::Error>> {
    if !Path::new("Cargo.toml").exists() {
        return Err("Error: No Cargo.toml found in current directory. Please run this command from the root of a Rust project.".into());
    }
    Ok(())
}

fn ensure_utility_files(rust_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // Ensure common.rs exists
    let common_path = rust_dir.join("common.rs");
    if !common_path.exists() {
        let common_content = include_str!("../../src/common.rs");
        fs::write(&common_path, common_content)?;
        println!("Created common.rs");
    }
    
    // Ensure solution_utils.rs exists
    let solution_utils_path = rust_dir.join("solution_utils.rs");
    if !solution_utils_path.exists() {
        let solution_utils_content = include_str!("../../src/solution_utils.rs");
        fs::write(&solution_utils_path, solution_utils_content)?;
        println!("Created solution_utils.rs");
    }
    
    Ok(())
}

fn ensure_lib_rs_and_add_module(rust_dir: &Path, module_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let lib_path = rust_dir.join("lib.rs");
    
    // Read or create lib.rs
    let mut lib_content = if lib_path.exists() {
        fs::read_to_string(&lib_path)?
    } else {
        String::from("// LeetCode solutions library\n\n")
    };
    
    // Check if utility modules are missing and add them
    if rust_dir.join("common.rs").exists() && !lib_content.contains("mod common") {
        if !lib_content.contains("// Core modules") {
            lib_content.push_str("// Core modules\n");
        }
        lib_content.push_str("pub mod common;\n");
        println!("Added common module to lib.rs");
    }
    
    if rust_dir.join("solution_utils.rs").exists() && !lib_content.contains("mod solution_utils") {
        lib_content.push_str("pub mod solution_utils;\n");
        println!("Added solution_utils module to lib.rs");
    }
    
    // Add problem solutions section if not present
    if !lib_content.contains("// Problem solutions") {
        lib_content.push_str("\n// Problem solutions\n");
    }
    
    // Add the new module if not already present
    let mod_declaration = format!("pub mod {};\n", module_name);
    if !lib_content.contains(&format!("mod {}", module_name)) {
        lib_content.push_str(&mod_declaration);
        println!("Added module {} to lib.rs", module_name);
    }
    
    // Write the updated content
    fs::write(&lib_path, lib_content)?;
    
    Ok(())
}

fn read_template(template_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let template_path = Path::new("templates").join(template_name);
    Ok(fs::read_to_string(template_path)?)
}

fn parse_leetcode_url(url: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let parsed_url = Url::parse(url)?;
    let path = parsed_url.path();
    
    // Extract slug from path like "/problems/roman-to-integer/"
    let re = Regex::new(r"/problems/([^/]+)/")?;
    let captures = re.captures(path)
        .ok_or("Invalid LeetCode URL format")?;
    
    let slug = captures.get(1)
        .ok_or("Could not extract problem slug")?
        .as_str()
        .to_string();
    
    Ok((slug.clone(), slug))
}

fn extract_problem_data_from_api(slug: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let client = Client::new();
    
    // Try to get problem info from LeetCode's GraphQL API
    let query = format!(r#"{{
        "query": "query getQuestionDetail($titleSlug: String!) {{ question(titleSlug: $titleSlug) {{ questionId title content exampleTestcases codeSnippets {{ lang code }} }} }}",
        "variables": {{ "titleSlug": "{}" }}
    }}"#, slug);
    
    let response = client
        .post("https://leetcode.com/graphql")
        .header("Content-Type", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .body(query)
        .send()?;
    
    if response.status().is_success() {
        let json: Value = response.json()?;
        
        if let Some(question) = json["data"]["question"].as_object() {
            let number = question["questionId"]
                .as_str()
                .map(|n| format!("{:04}", n.parse::<u32>().unwrap_or(0)))
                .unwrap_or_else(|| "0000".to_string());
            
            let title = question["title"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string();
            
            return Ok((number, title));
        }
    }
    
    // Fallback: extract from URL slug
    let title = slug.split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    
    Ok(("0000".to_string(), title))
}

fn normalize_function_name(name: &str) -> String {
    // Handle function names that start with numbers
    let normalized = match name {
        "3sum" => "three_sum",
        "4sum" => "four_sum", 
        "2sum" => "two_sum",
        name if name.chars().next().unwrap_or('a').is_ascii_digit() => {
            // For other numeric prefixes, convert to word form
            let first_char = name.chars().next().unwrap();
            let rest = &name[1..];
            let word_form = match first_char {
                '0' => "zero",
                '1' => "one", 
                '2' => "two",
                '3' => "three",
                '4' => "four",
                '5' => "five",
                '6' => "six",
                '7' => "seven",
                '8' => "eight",
                '9' => "nine",
                _ => "num"
            };
            return format!("{}_{}", word_form, rest);
        },
        _ => name
    };
    normalized.to_string()
}

fn extract_function_signature_from_code(code: &str) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    // Try to extract function signature from Rust code snippet
    
    // Pattern 1: impl Solution { pub fn ... } (with multiline support)
    let impl_regex = Regex::new(r"(?s)impl\s+Solution\s*\{.*?pub\s+fn\s+(\w+)\s*\((.*?)\)\s*->\s*([^{]+)\s*\{")?;
    if let Some(captures) = impl_regex.captures(code) {
        let raw_function_name = captures.get(1).unwrap().as_str();
        let function_name = normalize_function_name(raw_function_name);
        let parameters = captures.get(2).unwrap().as_str().to_string();
        let return_type = captures.get(3).unwrap().as_str().trim().to_string();
        return Ok((function_name, parameters, return_type));
    }
    
    // Pattern 2: pub fn ... (standalone function)
    let func_regex = Regex::new(r"pub\s+fn\s+(\w+)\s*\((.*?)\)\s*->\s*([^{]+)\s*\{")?;
    if let Some(captures) = func_regex.captures(code) {
        let raw_function_name = captures.get(1).unwrap().as_str();
        let function_name = normalize_function_name(raw_function_name);
        let parameters = captures.get(2).unwrap().as_str().to_string();
        let return_type = captures.get(3).unwrap().as_str().trim().to_string();
        return Ok((function_name, parameters, return_type));
    }
    
    // Fallback for different patterns
    Err("Could not extract function signature".into())
}

fn parse_examples_from_content(content: &str, example_testcases: &str) -> Vec<TestCase> {
    let mut examples = Vec::new();
    
    // Try multiple regex patterns to extract examples from HTML content
    let regex_patterns = [
        // Pattern 1: <pre> tag with Input/Output
        r"(?s)<pre>\s*<strong>Input:</strong>\s*([^<\n]+)\s*<strong>Output:</strong>\s*([^<\n]+)",
        // Pattern 2: Example with Input/Output  
        r"(?s)<strong[^>]*>Example \d+:</strong>.*?<pre>\s*<strong>Input:</strong>\s*([^<\n]+)\s*<strong>Output:</strong>\s*([^<\n]+)",
        // Pattern 3: Simple Input/Output pattern
        r"(?s)<strong[^>]*>Input:</strong>\s*([^<\n]+).*?<strong[^>]*>Output:</strong>\s*([^<\n]+)",
        // Pattern 4: Alternative format
        r"(?s)<strong[^>]*>Example \d+:</strong>.*?<strong[^>]*>Input:</strong>\s*([^<\n]+).*?<strong[^>]*>Output:</strong>\s*([^<\n]+)",
    ];
    
    for pattern in &regex_patterns {
        let regex = Regex::new(pattern).unwrap();
        
        for captures in regex.captures_iter(content) {
            let input = captures.get(1)
                .map(|m| clean_html_content(m.as_str().trim()))
                .unwrap_or_default();
            let output = captures.get(2)
                .map(|m| clean_html_content(m.as_str().trim()))
                .unwrap_or_default();
            
            // Skip empty inputs/outputs
            if !input.is_empty() && !output.is_empty() {
                examples.push(TestCase {
                    input,
                    output,
                    explanation: None,
                });
            }
        }
        
        // If we found examples with this pattern, use them
        if !examples.is_empty() {
            return examples;
        }
    }
    
    // Fallback: If we have example_testcases but no outputs parsed from HTML,
    // use example_testcases as inputs only (since they don't contain outputs)
    if !example_testcases.is_empty() {
        let testcase_lines: Vec<&str> = example_testcases.lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        
        // Each line in example_testcases is typically an input, not input/output pairs
        for (i, line) in testcase_lines.iter().enumerate() {
            examples.push(TestCase {
                input: line.trim().to_string(),
                output: format!("// TODO: Expected output for test case {}", i + 1),
                explanation: None,
            });
        }
    }
    
    examples
}

fn clean_html_content(content: &str) -> String {
    content
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .trim()
        .to_string()
}

fn fetch_problem_info(url: &str) -> Result<(ProblemInfo, String, String), Box<dyn std::error::Error>> {
    let (slug, _) = parse_leetcode_url(url)?;
    
    let client = Client::new();
    
    // Get problem info from LeetCode's GraphQL API
    let query = format!(r#"{{
        "query": "query getQuestionDetail($titleSlug: String!) {{ question(titleSlug: $titleSlug) {{ questionId title content exampleTestcases codeSnippets {{ lang code }} }} }}",
        "variables": {{ "titleSlug": "{}" }}
    }}"#, slug);
    
    let response = client
        .post("https://leetcode.com/graphql")
        .header("Content-Type", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .body(query)
        .send()?;
    
    if response.status().is_success() {
        let json: Value = response.json()?;
        
        
        if let Some(question) = json["data"]["question"].as_object() {
            let number = question["questionId"]
                .as_str()
                .map(|n| format!("{:04}", n.parse::<u32>().unwrap_or(0)))
                .unwrap_or_else(|| "0000".to_string());
            
            let title = question["title"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string();
            
            let content = question["content"]
                .as_str()
                .unwrap_or("");
            
            let example_testcases = question["exampleTestcases"]
                .as_str()
                .unwrap_or("");
            
            // Extract problem description
            let problem_description = extract_problem_description(content);
            
            // Find Rust code snippet
            let mut rust_code = String::new();
            if let Some(snippets) = question["codeSnippets"].as_array() {
                for snippet in snippets {
                    let lang = snippet["lang"].as_str().unwrap_or("unknown");
                    if lang.to_lowercase() == "rust" {
                        rust_code = snippet["code"].as_str().unwrap_or("").to_string();
                        break;
                    }
                }
            }
            
            // Extract function signature
            let (function_name, parameters, return_type) = if !rust_code.is_empty() {
                extract_function_signature_from_code(&rust_code)
                    .unwrap_or_else(|_| {
                        let default_name = normalize_function_name(&slug.replace("-", "_"));
                        (default_name, "_input: i32".to_string(), "i32".to_string())
                    })
            } else {
                let default_name = normalize_function_name(&slug.replace("-", "_"));
                (default_name, "_input: i32".to_string(), "i32".to_string())
            };
            
            // Parse examples
            let examples = parse_examples_from_content(content, example_testcases);
            
            return Ok((ProblemInfo {
                number,
                slug,
                title,
                function_name,
                parameters,
                return_type,
                examples,
            }, rust_code, problem_description));
        }
    }
    
    // Fallback if API fails
    let (number, title) = extract_problem_data_from_api(&slug)
        .unwrap_or_else(|_| ("0000".to_string(), "Unknown".to_string()));
    
    let function_name = normalize_function_name(&slug.replace("-", "_"));
    
    Ok((ProblemInfo {
        number,
        slug,
        title,
        function_name,
        parameters: "_input: i32".to_string(),
        return_type: "i32".to_string(),
        examples: vec![],
    }, String::new(), String::new()))
}

fn create_rust_file_from_url(problem_info: &ProblemInfo, rust_code_snippet: &str, problem_description: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Check for Cargo.toml in current directory
    check_cargo_toml()?;
    
    // Use src directory in current directory
    let current_dir = std::env::current_dir()?;
    let rust_dir = current_dir.join("src");
    
    fs::create_dir_all(&rust_dir)?;
    
    // Ensure utility files exist
    ensure_utility_files(&rust_dir)?;

    // Create filename like lc_0013_roman_to_integer.rs
    let file_name = format!("lc_{}_{}.rs", problem_info.number, problem_info.slug.replace("-", "_"));
    let file_path = rust_dir.join(&file_name);

    if file_path.exists() {
        println!("File {} already exists, skipping creation", file_name);
        return Ok(());
    }

    // Generate the Rust code
    let rust_code = generate_rust_code(problem_info, rust_code_snippet, problem_description, &rust_dir);
    fs::write(&file_path, rust_code)?;

    // Update lib.rs to include the new module
    let module_name = file_name.trim_end_matches(".rs");
    ensure_lib_rs_and_add_module(&rust_dir, module_name)?;

    println!("Created: {}", file_path.display());
    Ok(())
}

fn determine_pattern_from_signature(rust_code: &str) -> bool {
    // Determine if we should use Solution struct pattern based on the code snippet
    rust_code.contains("impl Solution") || 
    rust_code.contains("struct Solution") ||
    // These problem types typically use Solution pattern
    rust_code.contains("TreeNode") ||
    rust_code.contains("ListNode") ||
    // Default to Solution pattern for complex data structures
    rust_code.contains("Option<Rc<RefCell<") ||
    rust_code.contains("Option<Box<")
}

#[derive(Debug, Clone, PartialEq)]
enum DataType {
    TreeNode,
    ListNode,
    Array,
    String,
    Integer,
}

fn detect_data_types_from_signature(rust_code: &str) -> Vec<DataType> {
    let mut data_types = Vec::new();
    
    // Detect TreeNode
    if rust_code.contains("TreeNode") || rust_code.contains("Option<Rc<RefCell<TreeNode>>>") {
        data_types.push(DataType::TreeNode);
    }
    
    // Detect ListNode  
    if rust_code.contains("ListNode") || rust_code.contains("Option<Box<ListNode>>") {
        data_types.push(DataType::ListNode);
    }
    
    // Detect arrays
    if rust_code.contains("Vec<") {
        data_types.push(DataType::Array);
    }
    
    // Detect strings
    if rust_code.contains("String") || rust_code.contains("&str") {
        data_types.push(DataType::String);
    }
    
    // Detect integers (common in LeetCode)
    if rust_code.contains("i32") || rust_code.contains("i64") || rust_code.contains("usize") {
        data_types.push(DataType::Integer);
    }
    
    // Remove duplicates
    data_types.sort_by_key(|dt| format!("{:?}", dt));
    data_types.dedup();
    
    data_types
}

fn generate_imports_for_data_types(data_types: &[DataType], rust_dir: &Path) -> String {
    let mut imports = Vec::new();
    
    // Only add the magical solution import if solution_utils.rs exists
    if rust_dir.join("solution_utils.rs").exists() {
        imports.push("use crate::solution_utils::LeetCodeSolution;".to_string());
    }
    
    // Add specific data type imports only if common.rs exists
    let common_exists = rust_dir.join("common.rs").exists();
    for data_type in data_types {
        match data_type {
            DataType::TreeNode => {
                if common_exists {
                    imports.push("use crate::common::TreeNode;".to_string());
                }
                imports.push("use std::rc::Rc;".to_string());
                imports.push("use std::cell::RefCell;".to_string());
            }
            DataType::ListNode => {
                if common_exists {
                    imports.push("use crate::common::ListNode;".to_string());
                }
            }
            _ => {} // Arrays, strings, integers don't need special imports
        }
    }
    
    // Remove duplicates and sort
    imports.sort();
    imports.dedup();
    
    imports.join("\n")
}

fn generate_test_imports_for_data_types(data_types: &[DataType], rust_dir: &Path) -> String {
    if rust_dir.join("solution_utils.rs").exists() && 
       data_types.iter().any(|dt| matches!(dt, DataType::TreeNode | DataType::ListNode | DataType::Array)) {
        "    use crate::solution_utils::SolutionUtils;".to_string()
    } else {
        "".to_string()
    }
}

fn generate_test_cases_from_examples(examples: &[TestCase], function_name: &str, use_solution_struct: bool, data_types: &[DataType]) -> Vec<String> {
    if examples.is_empty() {
        return vec![r#"// TODO: Add test cases from problem examples"#.to_string()];
    }
    
    examples.iter().enumerate().map(|(i, example)| {
        let function_call = if use_solution_struct {
            format!("Solution::{}", function_name)
        } else {
            function_name.to_string()
        };
        
        // Clean and format the input/output for Rust syntax
        let input_clean = clean_html_content(&example.input);
        let output_clean = clean_html_content(&example.output);
        
        // Generate input conversion based on detected data types
        let input_conversion = generate_input_conversion(&input_clean, data_types);
        let output_assertion = generate_output_assertion(&output_clean, data_types);
        
        // Determine if we should use magical utilities or advanced parameter parsing
        let should_use_magic = data_types.iter().any(|dt| matches!(dt, DataType::TreeNode | DataType::ListNode | DataType::Array)) ||
                                input_clean.contains('='); // Use magic path for multi-parameter inputs
        
        if should_use_magic {
            // Check if we have multiple parameters
            if input_clean.contains('=') {
                // Extract parameter names using the same careful parsing
                let mut params = Vec::new();
                let mut current_param = String::new();
                let mut bracket_depth = 0;
                let mut in_quotes = false;
                
                // Parse parameters carefully considering brackets and quotes
                for ch in input_clean.chars() {
                    match ch {
                        '[' if !in_quotes => {
                            bracket_depth += 1;
                            current_param.push(ch);
                        }
                        ']' if !in_quotes => {
                            bracket_depth -= 1;
                            current_param.push(ch);
                        }
                        '"' => {
                            in_quotes = !in_quotes;
                            current_param.push(ch);
                        }
                        ',' if bracket_depth == 0 && !in_quotes => {
                            params.push(current_param.trim().to_string());
                            current_param.clear();
                        }
                        _ => {
                            current_param.push(ch);
                        }
                    }
                }
                
                // Add the last parameter
                if !current_param.trim().is_empty() {
                    params.push(current_param.trim().to_string());
                }
                
                let param_names: Vec<&str> = params.iter().map(|param| {
                    if let Some(equals_pos) = param.find('=') {
                        param[..equals_pos].trim()
                    } else {
                        param.trim()
                    }
                }).collect();
                
                let function_call_with_params = format!("{}({})", function_call, param_names.join(", "));
                
                format!(
                    "// Test case {}: Input: {}, Expected: {}\n        {}\n        let result = {};\n        {};",
                    i + 1,
                    input_clean,
                    output_clean,
                    input_conversion,
                    function_call_with_params,
                    output_assertion
                )
            } else {
                format!(
                    "// Test case {}: Input: {}, Expected: {}\n        let input = {};\n        let result = {}(input);\n        {};",
                    i + 1,
                    input_clean,
                    output_clean,
                    input_conversion,
                    function_call,
                    output_assertion
                )
            }
        } else {
            // Fallback to original format for simple types
            let rust_input = convert_to_rust_syntax(&input_clean);
            let rust_output = convert_to_rust_syntax(&output_clean);
            
            format!(
                "// Test case {}: Input: {}, Expected: {}\n        assert_eq!({}({}), {});",
                i + 1,
                input_clean,
                output_clean,
                function_call,
                rust_input,
                rust_output
            )
        }
    }).collect()
}

fn generate_input_conversion(input: &str, data_types: &[DataType]) -> String {
    // Handle multiple parameters like "head = [1,2,3,4,5], n = 2"
    if input.contains('=') {
        let mut params = Vec::new();
        let mut current_param = String::new();
        let mut bracket_depth = 0;
        let mut in_quotes = false;
        
        // Parse parameters carefully considering brackets and quotes
        for ch in input.chars() {
            match ch {
                '[' if !in_quotes => {
                    bracket_depth += 1;
                    current_param.push(ch);
                }
                ']' if !in_quotes => {
                    bracket_depth -= 1;
                    current_param.push(ch);
                }
                '"' => {
                    in_quotes = !in_quotes;
                    current_param.push(ch);
                }
                ',' if bracket_depth == 0 && !in_quotes => {
                    params.push(current_param.trim().to_string());
                    current_param.clear();
                }
                _ => {
                    current_param.push(ch);
                }
            }
        }
        
        // Add the last parameter
        if !current_param.trim().is_empty() {
            params.push(current_param.trim().to_string());
        }
        
        let mut conversions = Vec::new();
        
        for param in params {
            if let Some(equals_pos) = param.find('=') {
                let param_name = param[..equals_pos].trim();
                let param_value = param[equals_pos + 1..].trim();
                
                // Handle ListNode parameters
                if data_types.contains(&DataType::ListNode) && param_value.starts_with('[') && param_value.ends_with(']') {
                    conversions.push(format!("let {} = Solution::list_from_array(\"{}\");", param_name, param_value));
                }
                // Handle TreeNode parameters  
                else if data_types.contains(&DataType::TreeNode) && (param_value.contains("null") || param_value.starts_with('[')) {
                    conversions.push(format!("let {} = Solution::tree_from_array(\"{}\");", param_name, param_value));
                }
                // Handle Array parameters (Vec<i32>, etc.)
                else if data_types.contains(&DataType::Array) && param_value.starts_with('[') && param_value.ends_with(']') {
                    let rust_value = convert_to_rust_syntax(param_value);
                    conversions.push(format!("let {} = {};", param_name, rust_value));
                }
                // Handle regular parameters
                else {
                    let rust_value = convert_to_rust_syntax(param_value);
                    conversions.push(format!("let {} = {};", param_name, rust_value));
                }
            }
        }
        
        return conversions.join("\n        ");
    }
    
    // Single parameter handling (original logic)
    // Check if input looks like a tree array
    if data_types.contains(&DataType::TreeNode) && input.trim_matches(['[', ']']).contains("null") {
        return format!("Solution::tree_from_array(\"{}\")", input);
    }
    
    // Check if input looks like a list array
    if data_types.contains(&DataType::ListNode) && input.starts_with('[') && input.ends_with(']') {
        return format!("Solution::list_from_array(\"{}\")", input);
    }
    
    // Check if input looks like a regular array
    if data_types.contains(&DataType::Array) && input.starts_with('[') && input.ends_with(']') {
        // Try to determine the array type
        let inner = input.trim_matches(['[', ']']);
        if inner.contains('"') {
            return format!("Solution::parse_string_array(\"{}\")", input);
        } else {
            return format!("Solution::parse_array::<i32>(\"{}\")", input);
        }
    }
    
    // Fallback to regular conversion
    convert_to_rust_syntax(input)
}

fn generate_output_assertion(output: &str, data_types: &[DataType]) -> String {
    // Check if output should use tree assertion
    if data_types.contains(&DataType::TreeNode) && (output.contains("null") || output.starts_with('[')) {
        return format!("Solution::assert_tree_eq(\"{}\", result)", output);
    }
    
    // Check if output should use list assertion
    if data_types.contains(&DataType::ListNode) && output.starts_with('[') && output.ends_with(']') {
        return format!("Solution::assert_list_eq(\"{}\", result)", output);
    }
    
    // Check if output should use array assertion
    if data_types.contains(&DataType::Array) && output.starts_with('[') && output.ends_with(']') {
        let rust_output = convert_to_rust_syntax(output);
        return format!("Solution::assert_array_eq({}, result)", rust_output);
    }
    
    // Fallback to regular assertion
    let rust_output = convert_to_rust_syntax(output);
    format!("assert_eq!(result, {})", rust_output)
}

fn convert_to_rust_syntax(value: &str) -> String {
    let trimmed = value.trim();
    
    // Handle variable assignments like "strs = [...]" - extract just the value part
    if let Some(equals_pos) = trimmed.find('=') {
        let value_part = trimmed[equals_pos + 1..].trim();
        return convert_to_rust_syntax(value_part);
    }
    
    // Handle arrays like ["flower","flow","flight"] -> vec!["flower".to_string(), "flow".to_string(), "flight".to_string()]
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        let inner = &trimmed[1..trimmed.len()-1];
        if inner.is_empty() {
            return "vec![]".to_string();
        }
        
        // Parse array elements
        let elements: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        let rust_elements: Vec<String> = elements.iter().map(|elem| {
            if elem.starts_with('"') && elem.ends_with('"') {
                // String element
                format!("{}.to_string()", elem)
            } else if elem.parse::<i32>().is_ok() {
                // Integer element
                elem.to_string()
            } else if elem.parse::<f64>().is_ok() {
                // Float element
                elem.to_string()
            } else if *elem == "true" || *elem == "false" {
                // Boolean element
                elem.to_string()
            } else {
                // Default to string if we can't determine type
                format!("\"{}\".to_string()", elem.trim_matches('"'))
            }
        }).collect();
        
        return format!("vec![{}]", rust_elements.join(", "));
    }
    
    // Handle strings
    if trimmed.starts_with('"') && trimmed.ends_with('"') {
        return format!("{}.to_string()", trimmed);
    }
    
    // Handle numbers
    if trimmed.parse::<i32>().is_ok() || trimmed.parse::<f64>().is_ok() {
        return trimmed.to_string();
    }
    
    // Handle booleans
    if trimmed == "true" || trimmed == "false" {
        return trimmed.to_string();
    }
    
    // Default: treat as string
    format!("\"{}\".to_string()", trimmed.trim_matches('"'))
}

fn extract_type_definitions(rust_code: &str) -> String {
    // Skip type definitions for ListNode and TreeNode since we have them in common.rs
    // Only extract custom types that aren't in our common module
    let mut definitions = Vec::new();
    
    // Check if this is a standard ListNode or TreeNode definition that we should skip
    if rust_code.contains("// Definition for singly-linked list") || 
       rust_code.contains("// Definition for a binary tree node") ||
       rust_code.contains("ListNode") ||
       rust_code.contains("TreeNode") {
        // Skip these since we have them in common.rs with magical utilities
        return String::new();
    }
    
    // Find the start of type definitions section (usually starts with // Definition for...)
    if rust_code.contains("// Definition for") {
        let lines: Vec<&str> = rust_code.lines().collect();
        let mut in_definition = false;
        let mut current_def = Vec::new();
        
        for line in lines {
            if line.contains("// Definition for") {
                in_definition = true;
                continue;
            }
            
            if in_definition {
                if line.starts_with("impl Solution") {
                    // End of definition section
                    break;
                }
                
                if line.starts_with("// ") || line.trim().is_empty() {
                    if line.starts_with("// ") {
                        let clean_line = line.strip_prefix("// ").unwrap_or(line);
                        current_def.push(clean_line);
                    } else if line.trim().is_empty() && !current_def.is_empty() {
                        current_def.push("");
                    }
                } else {
                    // End of commented section
                    break;
                }
            }
        }
        
        if !current_def.is_empty() {
            let def_text = current_def.join("\n").trim().to_string();
            if !def_text.is_empty() {
                definitions.push(def_text);
            }
        }
    }
    
    definitions.join("\n\n")
}

fn extract_problem_description(html_content: &str) -> String {
    // Extract the problem description from HTML content
    let description_regex = Regex::new(r"(?s)<div[^>]*data-track-load[^>]*>.*?<p>(.*?)</p>").unwrap();
    
    if let Some(captures) = description_regex.captures(html_content) {
        let desc = captures.get(1).unwrap().as_str();
        return clean_html_content(desc)
            .lines()
            .take(5) // Take first 5 lines to keep comment manageable
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(200) // Limit to 200 chars
            .collect::<String>()
            + if desc.len() > 200 { "..." } else { "" };
    }
    
    // Fallback: extract from any paragraph tag
    let simple_p_regex = Regex::new(r"(?s)<p>(.*?)</p>").unwrap();
    if let Some(captures) = simple_p_regex.captures(html_content) {
        let desc = captures.get(1).unwrap().as_str();
        return clean_html_content(desc)
            .chars()
            .take(200)
            .collect::<String>()
            + if desc.len() > 200 { "..." } else { "" };
    }
    
    String::new()
}

fn generate_rust_code(problem_info: &ProblemInfo, rust_code_snippet: &str, problem_description: &str, rust_dir: &Path) -> String {
    let use_solution_struct = determine_pattern_from_signature(rust_code_snippet);
    
    // 🎯 Detect data types from function signature
    let data_types = detect_data_types_from_signature(rust_code_snippet);
    
    // 🎯 Generate imports including magical solution utilities
    let imports = generate_imports_for_data_types(&data_types, rust_dir);
    let imports_section = if !imports.is_empty() {
        format!("{}\n\n", imports)
    } else {
        String::new()
    };
    
    // 🎯 Generate test cases with magical utilities
    let test_cases = generate_test_cases_from_examples(&problem_info.examples, &problem_info.function_name, use_solution_struct, &data_types);
    let type_definitions = extract_type_definitions(rust_code_snippet);

    // 🎯 Generate test imports for magical utilities
    let test_imports = generate_test_imports_for_data_types(&data_types, rust_dir);
    let test_imports_section = if !test_imports.is_empty() {
        format!("{}\n", test_imports)
    } else {
        String::new()
    };

    let test_functions = test_cases.iter().enumerate()
        .map(|(i, test_case)| {
            format!(r#"    #[test]
    fn test_example_{}() {{
        {}
    }}"#, i + 1, test_case)
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let type_defs_section = if !type_definitions.is_empty() {
        format!("{}\n\n", type_definitions)
    } else {
        String::new()
    };

    // Generate problem description comment
    let description_comment = if !problem_description.is_empty() {
        format!("// {}: {}\n// {}\n// LeetCode URL: https://leetcode.com/problems/{}/\n\n", 
                problem_info.number, 
                problem_info.title,
                problem_description,
                problem_info.slug)
    } else {
        format!("// {}: {}\n// LeetCode URL: https://leetcode.com/problems/{}/\n\n", 
                problem_info.number, 
                problem_info.title,
                problem_info.slug)
    };

    // 🎯 Generate magic line for solution utilities
    let magic_line = if rust_dir.join("solution_utils.rs").exists() && 
                        data_types.iter().any(|dt| matches!(dt, DataType::TreeNode | DataType::ListNode | DataType::Array)) {
        "\n// ✨ THE MAGIC LINE ✨ - This gives us ALL test utilities!\nimpl LeetCodeSolution for Solution {}\n"
    } else {
        ""
    };

    if use_solution_struct {
        // Solution struct pattern
        format!(r#"{}{}{}impl Solution {{
    pub fn {}({}) -> {} {{
        // TODO: Implement solution
        todo!()
    }}
}}

pub struct Solution;{}
#[cfg(test)]
mod tests {{
    use super::*;
{}
{}
}}
"#, description_comment, imports_section, type_defs_section, problem_info.function_name, problem_info.parameters, problem_info.return_type, magic_line, test_imports_section, test_functions)
    } else {
        // Standalone function pattern  
        format!(r#"{}{}{}pub fn {}({}) -> {} {{
    // TODO: Implement solution
    todo!()
}}

#[cfg(test)]
mod tests {{
    use super::*;
{}
{}
}}
"#, description_comment, imports_section, type_defs_section, problem_info.function_name, problem_info.parameters, problem_info.return_type, test_imports_section, test_functions)
    }
}

fn debug_problem_info(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    check_cargo_toml()?;
    println!("🔍 Debug: Fetching problem information from: {}", url);
    println!("{}", "=".repeat(80));
    
    let (slug, _) = parse_leetcode_url(url)?;
    println!("📝 Extracted slug: {}", slug);
    println!();
    
    let client = Client::new();
    
    // Get problem info from LeetCode's GraphQL API
    let query = format!(r#"{{
        "query": "query getQuestionDetail($titleSlug: String!) {{ question(titleSlug: $titleSlug) {{ questionId title content exampleTestcases codeSnippets {{ lang code }} }} }}",
        "variables": {{ "titleSlug": "{}" }}
    }}"#, slug);
    
    println!("📡 GraphQL Query:");
    println!("{}", serde_json::to_string_pretty(&serde_json::from_str::<serde_json::Value>(&query)?)?);
    println!();
    
    let response = client
        .post("https://leetcode.com/graphql")
        .header("Content-Type", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .body(query)
        .send()?;
    
    println!("📥 Response Status: {}", response.status());
    println!();
    
    if response.status().is_success() {
        let json: Value = response.json()?;
        
        println!("📊 Full API Response:");
        println!("{}", serde_json::to_string_pretty(&json)?);
        println!();
        
        if let Some(question) = json["data"]["question"].as_object() {
            println!("🎯 Parsed Information:");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            
            let number = question["questionId"]
                .as_str()
                .map(|n| format!("{:04}", n.parse::<u32>().unwrap_or(0)))
                .unwrap_or_else(|| "0000".to_string());
            println!("🔢 Problem Number: {}", number);
            
            let title = question["title"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string();
            println!("📋 Title: {}", title);
            
            let content = question["content"].as_str().unwrap_or("");
            println!("📝 Content Length: {} characters", content.len());
            println!("📝 Content Preview (first 200 chars):");
            println!("{}", &content.chars().take(200).collect::<String>());
            if content.len() > 200 {
                println!("... (truncated)");
            }
            println!();
            
            let example_testcases = question["exampleTestcases"].as_str().unwrap_or("");
            println!("🧪 Example Test Cases:");
            if example_testcases.is_empty() {
                println!("  (none)");
            } else {
                println!("{}", example_testcases);
            }
            println!();
            
            // Code snippets analysis
            if let Some(snippets) = question["codeSnippets"].as_array() {
                println!("💻 Available Code Snippets ({} languages):", snippets.len());
                for snippet in snippets {
                    let lang = snippet["lang"].as_str().unwrap_or("unknown");
                    let code = snippet["code"].as_str().unwrap_or("");
                    println!("  • {}: {} characters", lang, code.len());
                }
                println!();
                
                // Show Rust code specifically
                for snippet in snippets {
                    if snippet["lang"].as_str().unwrap_or("").to_lowercase() == "rust" {
                        let rust_code = snippet["code"].as_str().unwrap_or("");
                        println!("🦀 Rust Code Snippet:");
                        println!("{}", rust_code);
                        println!();
                        
                        // Try to extract function signature
                        match extract_function_signature_from_code(rust_code) {
                            Ok((function_name, parameters, return_type)) => {
                                println!("✅ Successfully extracted function signature:");
                                println!("   Function: {}", function_name);
                                println!("   Parameters: {}", parameters);
                                println!("   Return Type: {}", return_type);
                            }
                            Err(e) => {
                                println!("❌ Failed to extract function signature: {}", e);
                            }
                        }
                        println!();
                        
                        // Check pattern detection
                        let uses_solution_struct = determine_pattern_from_signature(rust_code);
                        println!("🏗️  Pattern Detection: {}", 
                               if uses_solution_struct { "Solution struct" } else { "Standalone function" });
                        
                        // Extract type definitions
                        let type_definitions = extract_type_definitions(rust_code);
                        if !type_definitions.is_empty() {
                            println!("🏷️  Type Definitions Found:");
                            println!("{}", type_definitions);
                        } else {
                            println!("🏷️  No type definitions found");
                        }
                        println!();
                        break;
                    }
                }
            } else {
                println!("❌ No code snippets found in response");
            }
            
            // Parse examples
            let examples = parse_examples_from_content(content, example_testcases);
            println!("📋 Parsed Examples ({} found):", examples.len());
            for (i, example) in examples.iter().enumerate() {
                println!("  Example {}:", i + 1);
                println!("    Input: {}", example.input);
                println!("    Output: {}", example.output);
                if let Some(explanation) = &example.explanation {
                    println!("    Explanation: {}", explanation);
                }
                println!();
            }
        } else {
            println!("❌ No question data found in API response");
        }
    } else {
        println!("❌ API request failed with status: {}", response.status());
    }
    
    Ok(())
}

fn create_new_problem(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("Fetching problem information from: {}", url);
    let (problem_info, rust_code_snippet, problem_description) = fetch_problem_info(url)?;
    
    println!("Problem: {} - {}", problem_info.number, problem_info.title);
    if !problem_info.examples.is_empty() {
        println!("Found {} test examples", problem_info.examples.len());
    }
    
    create_rust_file_from_url(&problem_info, &rust_code_snippet, &problem_description)?;
    
    Ok(())
}

fn create_leetcode_file(number: &str, use_python: bool) -> Result<(), Box<dyn std::error::Error>> {
    if use_python {
        let python_dir = Path::new("../python");
        fs::create_dir_all(&python_dir)?;

        let file_path = python_dir.join(format!("lc_{number}.py"));
        if !file_path.exists() {
            let template =
                read_template("python/solution.py.template")?.replace("{{number}}", number);
            fs::write(&file_path, template)?;
        }
    } else {
        // Check for Cargo.toml in current directory
        check_cargo_toml()?;
        
        let current_dir = std::env::current_dir()?;
        let rust_dir = current_dir.join("src");
        fs::create_dir_all(&rust_dir)?;
        
        // Ensure utility files exist
        ensure_utility_files(&rust_dir)?;

        let file_name = format!("lc_{number}.rs");
        let file_path = rust_dir.join(&file_name);

        if !file_path.exists() {
            let template =
                read_template("rust/leetcode.rs.template")?.replace("{{number}}", number);

            fs::write(&file_path, template)?;

            // Update lib.rs to include the new module
            let module_name = file_name.trim_end_matches(".rs");
            ensure_lib_rs_and_add_module(&rust_dir, module_name)?;
        }
    }

    Ok(())
}

fn run_leetcode(number: &str, use_python: bool) -> Result<(), Box<dyn std::error::Error>> {
    create_leetcode_file(number, use_python)?;

    if use_python {
        // Run Python solution with pytest-watch
        let file_path = format!("../python/lc_{number}.py");
        Command::new("ptw").arg("--now").arg(&file_path).status()?;
    } else {
        // Run tests with bacon in current directory
        Command::new("bacon")
            .arg("test")
            .arg("--")
            .arg(format!("lc_{number}"))
            .status()?;
    }

    Ok(())
}

fn main() {
    let args = Cli::parse();

    match args.command {
        Commands::Run {
            number,
            python,
            rust,
        } => {
            if !python && !rust {
                eprintln!("Error: Must specify either --python or --rust");
                std::process::exit(1);
            }
            if let Err(e) = run_leetcode(&number, python) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::New { url } => {
            if let Err(e) = create_new_problem(&url) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Debug { url } => {
            if let Err(e) = debug_problem_info(&url) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}