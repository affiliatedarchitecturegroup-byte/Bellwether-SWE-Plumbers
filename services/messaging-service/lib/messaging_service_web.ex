defmodule MessagingServiceWeb do
  @moduledoc """
  The entrypoint for defining your web interface, such
  as controllers, views, channels, and so on.
  """

  def static_paths, do: ~w(assets fonts images favicon.ico robots.txt)

  def controller do
    quote do
      use Phoenix.Controller,
        formats: [:html, :json],
        layouts: [html: MessagingServiceWeb.Layouts]

      import Plug.Conn
      import MessagingServiceWeb.Gettext

      unquote(verified_routes())
    end
  end

  def view do
    quote do
      use Phoenix.View,
        root: "lib/messaging_service_web/templates",
        namespace: MessagingServiceWeb

      import Phoenix.Controller,
        only: [get_flash: 1, get_flash: 2, view_module: 1, view_template: 1]

      unquote(view_helpers())
    end
  end

  def live_view do
    quote do
      use Phoenix.LiveView,
        layout: {MessagingServiceWeb.Layouts, :app}

      unquote(html_helpers())
    end
  end

  def channel do
    quote do
      use Phoenix.Channel
      import MessagingServiceWeb.Gettext
    end
  end

  def router do
    quote do
      use Phoenix.Router

      import Plug.Conn
      import Phoenix.Controller
      import Phoenix.LiveView.Router
    end
  end

  defp view_helpers do
    quote do
      use Phoenix.HTML

      import Phoenix.LiveView.Helpers
      import Phoenix.View

      import MessagingServiceWeb.ErrorHelpers
      import MessagingServiceWeb.Gettext
      alias MessagingServiceWeb.Router.Helpers, as: Routes
    end
  end

  defp html_helpers do
    quote do
      unquote(escape())

      use Phoenix.HTML
      import MessagingServiceWeb.Gettext

      alias Phoenix.LiveView.JS

      unquote(verified_routes())
    end
  end

  def verified_routes do
    quote do
      use Phoenix.VerifiedRoutes,
        endpoint: MessagingServiceWeb.Endpoint,
        router: MessagingServiceWeb.Router,
        statics: MessagingServiceWeb.static_paths()
    end
  end

  def escape do
    quote do
      def escape(text) when is_binary(text) do
        text
        |> Phoenix.HTML.html_escape()
        |> Phoenix.HTML.safe_to_string()
      end

      def escape(other), do: other
    end
  end

  @doc """
  When used, dispatch to the appropriate controller/view/etc.
  """
  defmacro __using__(which) when is_atom(which) do
    apply(__MODULE__, which, [])
  end
end