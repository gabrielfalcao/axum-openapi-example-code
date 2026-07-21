fn main()
{
    println!("cargo::rustc-env=SWAGGER_UI_DOWNLOAD_URL=https://github.com/swagger-api/swagger-ui/archive/refs/tags/v5.32.10.zip");
    // println!("cargo::rerun-if-changed=SWAGGER_UI_DOWNLOAD_URL");
    // println!("cargo::rerun-if-env-changed=SWAGGER_UI_DOWNLOAD_URL")
}
