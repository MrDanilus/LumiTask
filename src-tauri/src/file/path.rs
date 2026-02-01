use std::{env::var, path::{Path, PathBuf}};

pub fn resolve_path(file: String) -> Result<PathBuf, String>{
    let mut subpath = PathBuf::new();
    subpath.push("com.airfish.lumi-task");
    file.split("/").for_each(|p| {subpath.push(p);});

    #[cfg(target_family="unix")]
    {
        let local_app_data = match var("HOME"){
            Ok(res) => res,
            Err(err) => return Err(err.to_string())
        };
        let path = Path::new(&local_app_data);
        return Ok(path.join(subpath));
    }

    #[cfg(target_family="windows")]
    {
        let local_app_data = match var("LocalAppData"){
            Ok(res) => res,
            Err(err) => return Err(err.to_string())
        };
        let path = Path::new(&local_app_data);
        return Ok(path.join(subpath));
    }

    #[cfg(target_family="wasm")]
    return Err("ResolvePath not available in WASM".to_string())
}