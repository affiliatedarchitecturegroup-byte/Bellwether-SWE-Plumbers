defmodule MessagingServiceWeb.Router do
  use MessagingServiceWeb, :router

  pipeline :api do
    plug :accepts, ["json"]
  end

  scope "/", MessagingServiceWeb do
    pipe_through :api

    get "/health", HealthController, :health
  end

  scope "/api/v1", MessagingServiceWeb do
    pipe_through :api

    resources "/channels", ChannelController, except: [:new, :edit]
    resources "/messages", MessageController, except: [:new, :edit]

    get "/channels/:channel_id/messages", MessageController, :get_channel_messages
    get "/direct-messages/:user_id_1/:user_id_2", MessageController, :get_direct_messages
  end

  # Enable LiveDashboard in development
  if Application.compile_env(:messaging_service, :dev_routes) do
    import Phoenix.LiveDashboard.Router

    scope "/dev" do
      pipe_through [:fetch_session, :protect_from_forgery]

      live_dashboard "/dashboard", metrics: MessagingServiceWeb.Telemetry
    end
  end
end