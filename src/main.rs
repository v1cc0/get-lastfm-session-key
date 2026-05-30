use std::io::{self, Write};

fn main() {
    // 1. 解析命令行参数
    let args: Vec<String> = std::env::args().collect();
    let mut api_key_arg = None;
    let mut api_secret_arg = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-k" | "--api-key" => {
                if i + 1 < args.len() {
                    api_key_arg = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("Error: --api-key requires a value.");
                    std::process::exit(1);
                }
            }
            "-s" | "--api-secret" => {
                if i + 1 < args.len() {
                    api_secret_arg = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("Error: --api-secret requires a value.");
                    std::process::exit(1);
                }
            }
            "-h" | "--help" => {
                print_help(&args[0]);
                std::process::exit(0);
            }
            _ => {
                eprintln!("Error: Unknown argument '{}'", args[i]);
                print_help(&args[0]);
                std::process::exit(1);
            }
        }
    }

    // 2. 如果未提供参数，尝试从环境变量读取
    let mut api_key = api_key_arg
        .or_else(|| std::env::var("LASTFM_API_KEY").ok())
        .map(|s| s.trim().to_string());
    let mut api_secret = api_secret_arg
        .or_else(|| std::env::var("LASTFM_API_SECRET").ok())
        .map(|s| s.trim().to_string());

    // 3. 如果依然未提供，采用交互式输入
    if api_key.is_none() || api_key.as_ref().unwrap().is_empty() {
        print!("Enter your Last.fm API Key: ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        api_key = Some(input.trim().to_string());
    }

    if api_secret.is_none() || api_secret.as_ref().unwrap().is_empty() {
        print!("Enter your Last.fm API Secret: ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        api_secret = Some(input.trim().to_string());
    }

    let api_key = api_key.unwrap();
    let api_secret = api_secret.unwrap();

    if api_key.is_empty() || api_secret.is_empty() {
        eprintln!("Error: Both API Key and API Secret must be provided.");
        std::process::exit(1);
    }

    // 创建 HTTP 客户端
    let client = match reqwest::blocking::Client::builder()
        .user_agent("get-lastfm-session-key/0.1.0 (Rust CLI)")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to initialize HTTP client: {}", e);
            std::process::exit(1);
        }
    };

    println!("\n[1/3] Requesting a temporary token from Last.fm...");

    // 4. 调用 auth.getToken
    let token_method = "auth.getToken";
    let token_sig = calculate_sig(
        &[("api_key", &api_key), ("method", token_method)],
        &api_secret,
    );

    let token_params = [
        ("api_key", api_key.as_str()),
        ("method", token_method),
        ("api_sig", token_sig.as_str()),
    ];

    let token_res = match client
        .post("https://ws.audioscrobbler.com/2.0/")
        .form(&token_params)
        .send()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Network request failed: {}", e);
            std::process::exit(1);
        }
    };

    let token_body = match token_res.text() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to read response body: {}", e);
            std::process::exit(1);
        }
    };

    // 检查并输出 API 错误
    check_api_error(&token_body);

    let token = match extract_tag_value(&token_body, "token") {
        Some(t) => t,
        None => {
            eprintln!("Failed to parse token from response. Raw response:\n{}", token_body);
            std::process::exit(1);
        }
    };

    // 5. 引导用户在浏览器中授权
    let auth_url = format!(
        "https://www.last.fm/api/auth/?api_key={}&token={}",
        api_key, token
    );

    println!("\n[2/3] Open this URL in your browser and authorize the application:");
    println!("\n      {}\n", auth_url);
    print!("After you have authorized in the browser, press Enter here to continue...");
    io::stdout().flush().unwrap();
    let mut temp = String::new();
    io::stdin().read_line(&mut temp).unwrap();

    println!("\n[3/3] Fetching the permanent Session Key...");

    // 6. 调用 auth.getSession
    let session_method = "auth.getSession";
    let session_sig = calculate_sig(
        &[
            ("api_key", &api_key),
            ("method", session_method),
            ("token", &token),
        ],
        &api_secret,
    );

    let session_params = [
        ("api_key", api_key.as_str()),
        ("method", session_method),
        ("token", token.as_str()),
        ("api_sig", session_sig.as_str()),
    ];

    let session_res = match client
        .post("https://ws.audioscrobbler.com/2.0/")
        .form(&session_params)
        .send()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Network request failed: {}", e);
            std::process::exit(1);
        }
    };

    let session_body = match session_res.text() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to read response body: {}", e);
            std::process::exit(1);
        }
    };

    check_api_error(&session_body);

    let session_key = match extract_tag_value(&session_body, "key") {
        Some(k) => k,
        None => {
            eprintln!("Failed to parse session key from response. Raw response:\n{}", session_body);
            std::process::exit(1);
        }
    };

    let username = extract_tag_value(&session_body, "name").unwrap_or_else(|| "Unknown".to_string());

    println!("\nSuccess! Authenticated as Last.fm user: {}", username);
    println!("\nYour Last.fm SESSION KEY is:\n");
    println!("  {}", session_key);
    println!("\nKeep it secret! You can now paste it into your scripts or apps.");
}

/// 计算 Last.fm API 的签名 (api_sig)
/// 算法：所有参数按字典序排序，依次拼接 `name + value`，最后加上 `api_secret` 并计算 MD5 小写十六进制
fn calculate_sig(params: &[(&str, &str)], api_secret: &str) -> String {
    let mut sorted = params.to_vec();
    sorted.sort_by_key(|&(k, _)| k);

    let mut sig_str = String::new();
    for (k, v) in sorted {
        sig_str.push_str(k);
        sig_str.push_str(v);
    }
    sig_str.push_str(api_secret);

    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    hasher.update(sig_str.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut out, "{byte:02x}").expect("writing to String cannot fail");
    }
    out
}

/// 从极简 XML 中提取指定 tag 的值
/// 鉴于 Last.fm 接口返回非常固定简单的 XML，使用字符串操作既快又完全规避了庞大的外部 XML 依赖
fn extract_tag_value(xml: &str, tag: &str) -> Option<String> {
    let open_start_pat = format!("<{}", tag);
    let open_start = xml.find(&open_start_pat)?;
    let open_end = xml[open_start..].find('>')? + open_start;
    let start_idx = open_end + 1;

    let close_tag = format!("</{}>", tag);
    let end_idx = xml[start_idx..].find(&close_tag)? + start_idx;

    if start_idx <= end_idx {
        Some(xml[start_idx..end_idx].trim().to_string())
    } else {
        None
    }
}


/// 统一检查 Last.fm 接口是否返回错误并输出
fn check_api_error(xml: &str) {
    if let Some(err_msg) = extract_tag_value(xml, "error") {
        let code = xml
            .find("code=\"")
            .and_then(|idx| {
                let start = idx + 6;
                xml[start..].find('"').map(|end| xml[start..start + end].to_string())
            })
            .unwrap_or_else(|| "unknown".to_string());

        eprintln!("\nLast.fm API Error (Code {}): {}", code, err_msg);
        std::process::exit(1);
    }
}

/// 打印命令行帮助菜单
fn print_help(bin_name: &str) {
    println!("Get Last.fm Session Key");
    println!("A highly portable, zero-configuration Rust CLI tool to generate a Last.fm Session Key.");
    println!("\nUSAGE:");
    println!("    {} [OPTIONS]", bin_name);
    println!("\nOPTIONS:");
    println!("    -k, --api-key <KEY>       Your Last.fm API key");
    println!("    -s, --api-secret <SECRET> Your Last.fm API secret");
    println!("    -h, --help                Prints this help information");
    println!("\nIf options are not provided, the CLI will look for LASTFM_API_KEY and");
    println!("LASTFM_API_SECRET environment variables, or fallback to interactive inputs.");
}
