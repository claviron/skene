use skene::Runner;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> skene::Result<()> {
    Runner::from_args()?.run().await
}
