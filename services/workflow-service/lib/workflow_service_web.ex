defmodule WorkflowServiceWeb do
  @moduledoc """
  The entrypoint for defining your web interface, such
  as controllers, views, channels, and so on.

  This can be used in your application as:

      use WorkflowServiceWeb, :controller
      use WorkflowServiceWeb, :view

  The definitions below will be executed for every view,
  controller, etc, so keep them short and clean, focused
  on imports, uses and aliases.

  Do not define functions inside the quoted expressions
  below. Instead, define any helper function in modules
  and import those modules here.
  """

  def static_paths, do: ~w(assets fonts images favicon.ico robots.txt)

  def controller do
    quote do
      use Phoenix.Controller,
        formats: [:html, :json],
        layouts: [html: WorkflowServiceWeb.Layouts]

      import Plug.Conn
      import WorkflowServiceWeb.Gettext

      unquote(verified_routes())
    end
  end

  def view do
    quote do
      use Phoenix.View,
        root: "lib/workflow_service_web/templates",
        namespace: WorkflowServiceWeb

      # Import convenience functions from controllers
      import Phoenix.Controller,
        only: [get_flash: 1, get_flash: 2, view_module: 1, view_template: 1]

      # Include shared imports and aliases for views
      unquote(view_helpers())
    end
  end

  def live_view do
    quote do
      use Phoenix.LiveView,
        layout: {WorkflowServiceWeb.Layouts, :app}

      unquote(html_helpers())
    end
  end

  def live_component do
    quote do
      use Phoenix.LiveComponent

      unquote(view_helpers())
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

  def channel do
    quote do
      use Phoenix.Channel
      import WorkflowServiceWeb.Gettext
    end
  end

  defp view_helpers do
    quote do
      # Use all HTML functionality (forms, tags, etc)
      use Phoenix.HTML

      # Import LiveView and .heex helpers (live_render, <.form>, etc)
      import Phoenix.LiveView.Helpers

      # Import basic rendering functionality (render, render_layout, etc)
      import Phoenix.View

      import WorkflowServiceWeb.ErrorHelpers
      import WorkflowServiceWeb.Gettext
      alias WorkflowServiceWeb.Router.Helpers, as: Routes
    end
  end

  defp html_helpers do
    quote do
      # HTML escaping functionality
      unquote(escape())

      # Core UI components and translation
      import Phoenix.HTML
      import WorkflowServiceWeb.Gettext

      # Shortcut for generating JS commands
      alias Phoenix.LiveView.JS

      # Routes generation with the ~p sigil
      unquote(verified_routes())
    end
  end

  def verified_routes do
    quote do
      use Phoenix.VerifiedRoutes,
        endpoint: WorkflowServiceWeb.Endpoint,
        router: WorkflowServiceWeb.Router,
        statics: WorkflowServiceWeb.static_paths()
    end
  end

  def escape do
    quote do
      # Phoenix.HTML provides `escape/1` but it escapes all HTML tags
      # We want to keep some tags like <br> and <p> for markdown content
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