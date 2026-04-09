use trpl::{Either, Html};
use std::time::Duration;

async fn fetch_data(url: &str) ->(String, usize){
    let response = trpl::get(url).await;
    let text = response.text().await;

    (url.to_string(), text.len())
}

fn main(){
    trpl::block_on (async{
    let urls = vec![
            "https://google.com",
            "https://tasflex.com",
            "https://tasflex.co.ke",
            "https://jodhiambo.co.ke",
        ];


        let futures : Vec<_> = urls.iter()
        .map(|url| fetch_data(url))
        .collect();

println!("Starting Mega Race for {} urls", urls.len());


        let work = trpl::join_all(futures);

        let timeout = trpl::sleep(Duration::from_secs(5));

        match trpl::select(work, timeout).await{
            Either::Left(results) =>{
                for (url, size) in results{
                    println!("{url} is {size} long");
                }
            }

            Either::Right(_) =>{
                println!("Error, one or more sites was too slow")
            }
        }
    

    })
} 