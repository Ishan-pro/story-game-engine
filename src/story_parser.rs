use std::fs::read_to_string;
use crate::Scene;
use crate::utils::Typer;
use std::result::Result;
use std::cell::RefCell;

pub(crate) fn parse_file(file_name: String) -> Result<Scene, String> {
    let mut first_scene:Option<Scene> = None;
    if let Ok(content) =  read_to_string(&file_name) {
        let lines:Vec<&str> = content.split("\n").collect();
        for line in lines {
            let text_title =line.split("Scene: ").collect::<Vec<&str>>();
            if text_title.len() == 1 {
                continue;
            }
            let text_title = text_title[1].to_string();
            let parsed_scene = Scene {
                text: RefCell::new(Typer::new(0.1, text_title.to_string())),
                next_scene: None,
            };
           match first_scene {
               Some(ref mut scene) => {
                   let mut next = scene;
                   while let Some(ref mut next_scene) = next.next_scene {
                       next = &mut *next_scene;
                   }
                   next.next_scene = Some(Box::new(parsed_scene));
               },
               None => {
                   first_scene = Some(parsed_scene);
               }
           }
        }
    } else {
        return Err(format!("Could not read file {}", &file_name))
    }

    if let Some(scene) = first_scene {
        Ok(scene)
    } else {
        Err(format!("Could not read file {}", &file_name))
    }
}